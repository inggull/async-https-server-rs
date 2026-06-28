# async-https-server-rs

러스트 비동기 HTTPS 서버입니다.

## Dependencies

* `time`: <https://github.com/inggull/time-rs>
* `log`: <https://github.com/inggull/log-rs>
* `masync`: <https://github.com/inggull/masync-rs>

## Example

```rust
use std::io::Write;
use rustls::pki_types::pem::PemObject;

#[masync::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    print!("{{ip}}:{{port}} > ");
    std::io::stdout().flush()?;
    let mut addr = String::new();
    std::io::stdin().read_line(&mut addr)?;
    let mut addr: std::net::SocketAddr = addr.trim_end().parse()?;
    let port = addr.port();
    if port != 8080 && port != 4443 && port != 80 && port != 443 {
        log::error!("Use port number: 8080, 4443, 80, 443");
        return Ok(());
    }
    match port {
        8080 | 80 => {
            // HTTP
            let mut server = async_https_server::Server::new(addr, Some(vec![addr.ip(), "127.0.0.1".parse()?])).await?;
            server.run(/* request_handle */).await;
        }
        4443 | 443 => {
            // HTTPS
            // TLS config
            let cert = rustls::pki_types::CertificateDer::from_pem_file("certs/cert.pem")?;
            let chain = rustls::pki_types::CertificateDer::from_pem_file("certs/chain-only.pem")?;
            let privkey = rustls::pki_types::PrivateKeyDer::from_pem_file("certs/privkey.pem")?;
            let config = std::sync::Arc::new(rustls::ServerConfig::builder().with_no_client_auth().with_single_cert(vec![cert, chain], privkey)?);
            let mut tls_server = async_https_server::Server::new(addr, Some(vec![addr.ip(), "127.0.0.1".parse()?])).await?;
            let join_tls_server = masync::spawn(async move {
                tls_server.run_with_tls(/* request_handle_with_tls */, config).await;
            });

            // 리다이렉팅 서버
            addr.set_port(80);
            let mut server = async_https_server::Server::new(addr, Some(vec![addr.ip(), "127.0.0.1".parse()?])).await?;
            let join_server = masync::spawn(async move {
                server.run(/* redirect */).await;
            });
            join_tls_server.await;
            join_server.await;
        }
        _ => unreachable!(),
    }
    Ok(())
}
```
