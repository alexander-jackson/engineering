use std::net::SocketAddrV4;
use std::sync::Arc;
use std::time::Duration;

use color_eyre::eyre::{eyre, Result};
use rand::prelude::SmallRng;
use rand::Rng;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, RwLock};
use tokio_rustls::TlsAcceptor;

use crate::config::Protocol;
use crate::service_registry::ServiceRegistry;

/// How long a client has to close its side once the backend has closed.
const BACKEND_CLOSE_GRACE: Duration = Duration::from_secs(5);

pub struct TcpTlsProxy {
    service_registry: Arc<RwLock<ServiceRegistry>>,
    rng: Arc<Mutex<SmallRng>>,
    acceptor: TlsAcceptor,
}

impl TcpTlsProxy {
    pub fn new(
        service_registry: Arc<RwLock<ServiceRegistry>>,
        rng: Arc<Mutex<SmallRng>>,
        acceptor: TlsAcceptor,
    ) -> Self {
        Self {
            service_registry,
            rng,
            acceptor,
        }
    }

    pub async fn run(self, mut listener: TcpListener) {
        loop {
            if let Err(e) = self.try_handle_connection(&mut listener).await {
                tracing::warn!(%e, "failed to handle TCP TLS connection");
            }
        }
    }

    async fn try_handle_connection(&self, listener: &mut TcpListener) -> Result<()> {
        let (stream, peer_addr) = listener.accept().await?;

        let acceptor = self.acceptor.clone();
        let service_registry = Arc::clone(&self.service_registry);
        let rng = Arc::clone(&self.rng);

        tokio::spawn(async move {
            if let Err(e) = handle_connection(acceptor, service_registry, rng, stream).await {
                tracing::warn!(%peer_addr, %e, "error handling TCP TLS connection");
            }
        });

        Ok(())
    }
}

async fn handle_connection(
    acceptor: TlsAcceptor,
    service_registry: Arc<RwLock<ServiceRegistry>>,
    rng: Arc<Mutex<SmallRng>>,
    stream: TcpStream,
) -> Result<()> {
    let mut tls_stream = acceptor.accept(stream).await?;

    let sni = tls_stream
        .get_ref()
        .1
        .server_name()
        .ok_or_else(|| eyre!("no SNI hostname in TLS handshake"))?
        .to_owned();

    let read_lock = service_registry.read().await;

    let Some((downstreams, port)) = read_lock.find_downstreams(&sni, "", Protocol::Tcp) else {
        return Err(eyre!("no downstream found for SNI hostname {sni}"));
    };

    let downstream_addr = {
        let mut rng = rng.lock().await;
        let idx = rng.next_u32() as usize % downstreams.len();
        downstreams
            .get_index(idx)
            .ok_or_else(|| eyre!("no downstream available for {sni}"))?
            .addr
    };

    drop(read_lock);

    let addr = SocketAddrV4::new(downstream_addr, port);
    let mut backend = TcpStream::connect(addr).await?;

    proxy_streams(&mut tls_stream, &mut backend, BACKEND_CLOSE_GRACE).await?;

    Ok(())
}

/// Copies data in both directions between `client` and `backend`.
///
/// A client that finishes sending still receives the rest of the response. A backend that closes
/// gives the client `grace` to finish, after which the caller should drop both streams. Otherwise
/// the client could carry on writing into a connection that nothing will ever answer.
async fn proxy_streams<C, B>(client: C, backend: B, grace: Duration) -> std::io::Result<()>
where
    C: AsyncRead + AsyncWrite,
    B: AsyncRead + AsyncWrite,
{
    let (mut client_read, mut client_write) = tokio::io::split(client);
    let (mut backend_read, mut backend_write) = tokio::io::split(backend);

    let upstream = async {
        tokio::io::copy(&mut client_read, &mut backend_write).await?;
        backend_write.shutdown().await
    };

    let downstream = async {
        tokio::io::copy(&mut backend_read, &mut client_write).await?;
        client_write.shutdown().await
    };

    tokio::pin!(upstream, downstream);

    tokio::select! {
        result = &mut upstream => {
            result?;
            downstream.await
        }
        result = &mut downstream => {
            result?;
            tokio::time::timeout(grace, upstream).await.unwrap_or(Ok(()))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use color_eyre::eyre::Result;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::proxy_streams;

    const TIMEOUT: Duration = Duration::from_secs(1);

    #[tokio::test]
    async fn closes_the_client_connection_after_the_backend_closes() -> Result<()> {
        let (mut client, proxy_client) = tokio::io::duplex(64);
        let (backend, proxy_backend) = tokio::io::duplex(64);
        let proxy = tokio::spawn(proxy_streams(
            proxy_client,
            proxy_backend,
            Duration::from_millis(10),
        ));

        drop(backend);

        // the client never closes its side, so the proxy has to give up on it
        tokio::time::timeout(TIMEOUT, proxy).await???;

        assert!(client.write_all(b"query").await.is_err());

        Ok(())
    }

    #[tokio::test]
    async fn clients_can_stop_sending_and_still_receive_the_response() -> Result<()> {
        let (mut client, proxy_client) = tokio::io::duplex(64);
        let (mut backend, proxy_backend) = tokio::io::duplex(64);
        let proxy = tokio::spawn(proxy_streams(
            proxy_client,
            proxy_backend,
            Duration::from_millis(10),
        ));

        client.write_all(b"request").await?;
        client.shutdown().await?;

        let mut request = Vec::new();
        backend.read_to_end(&mut request).await?;
        assert_eq!(request, b"request");

        // longer than the grace period, which only applies when the backend closes first
        tokio::time::sleep(Duration::from_millis(50)).await;

        backend.write_all(b"response").await?;
        drop(backend);

        let mut response = Vec::new();
        client.read_to_end(&mut response).await?;
        assert_eq!(response, b"response");

        tokio::time::timeout(TIMEOUT, proxy).await???;

        Ok(())
    }
}
