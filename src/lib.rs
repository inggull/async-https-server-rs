// Copyright 2025 Junseop Weon

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at

//     http://www.apache.org/licenses/LICENSE-2.0

// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

pub struct Server {
    listener: masync::net::TcpListener,
    allow: Option<Vec<std::net::IpAddr>>,
}

impl Server {
    pub async fn new(addr: std::net::SocketAddr, allow: Option<Vec<std::net::IpAddr>>) -> Result<Server, Box<dyn std::error::Error + Send + Sync>> {
        let listener = masync::net::TcpListener::bind(addr).await?;
        Ok(Server { listener, allow })
    }

    pub fn is_allow(&self, peer_ip_addr: std::net::IpAddr) -> bool {
        if let Some(allow) = &self.allow {
            for ip_addr in allow {
                if peer_ip_addr == *ip_addr {
                    return true;
                }
            }
            false
        } else {
            true
        }
    }

    pub async fn run<'a, F, Fut>(&mut self, request_handle: F)
    where
        F: FnOnce(masync::net::TcpStream) -> Fut + Send + Sync + 'static + Clone,
        Fut: std::future::Future<Output = Result<(), Box<dyn std::error::Error>>> + Send + Sync,
    {
        log::info!("HTTP Server is running");
        loop {
            match self.listener.accept().await {
                Ok(mut tcp_stream) => {
                    let peer_addr = tcp_stream.addr();
                    if !self.is_allow(peer_addr.ip()) {
                        log::info!("Rejected connection \x1b[94m{}\x1b[0m that is not allowed", peer_addr);
                        let _ = tcp_stream.shutdown(std::net::Shutdown::Both).await;
                        continue;
                    }
                    let request_handle_clone = request_handle.clone();
                    masync::spawn(async move {
                        if let Err(e) = request_handle_clone(tcp_stream).await {
                            log::error!("\x1b[94m{}\x1b[0m: {}", peer_addr, e);
                        }
                    });
                }
                Err(e) => log::error!("Failed to connect to the client: {}", e),
            }
        }
    }

    pub async fn run_with_tls<'a, F, Fut>(&mut self, request_handle: F, server_config: std::sync::Arc<rustls::ServerConfig>)
    where
        F: FnOnce(masync::net::TcpStream, std::sync::Arc<rustls::ServerConfig>) -> Fut + Send + Sync + 'static + Clone,
        Fut: std::future::Future<Output = Result<(), Box<dyn std::error::Error>>> + Send + Sync,
    {
        log::info!("HTTPS Server is running");
        loop {
            match self.listener.accept().await {
                Ok(mut tcp_stream) => {
                    let peer_addr = tcp_stream.addr();
                    if !self.is_allow(peer_addr.ip()) {
                        log::info!("Rejected connection \x1b[94m{}\x1b[0m that is not allowed", peer_addr);
                        let _ = tcp_stream.shutdown(std::net::Shutdown::Both).await;
                        continue;
                    }
                    let request_handle_clone = request_handle.clone();
                    let server_config_clone = server_config.clone();
                    masync::spawn(async move {
                        if let Err(e) = request_handle_clone(tcp_stream, server_config_clone).await {
                            log::error!("\x1b[94m{}\x1b[0m: {}", peer_addr, e);
                        }
                    });
                }
                Err(e) => log::error!("Failed to connect to the client: {}", e),
            }
        }
    }
}