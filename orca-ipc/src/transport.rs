//! Transport traits and implementations for IPC

use crate::serialization::{Codec, BincodeCodec, FramedCodec};
use anyhow::Result;
use async_trait::async_trait;
use std::net::SocketAddr;
use tokio::io::{AsyncRead, AsyncWrite, AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream, TcpListener, TcpStream};
use tokio::sync::mpsc;

/// Transport trait for client connections
#[async_trait]
pub trait Transport: Send + Sync {
    type Stream: AsyncRead + AsyncWrite + Send + Unpin + 'static;

    async fn connect(&self, addr: &str) -> Result<Self::Stream>;
    async fn send(&self, stream: &mut Self::Stream, data: &[u8]) -> Result<()>;
    async fn receive(&self, stream: &mut Self::Stream) -> Result<Vec<u8>>;
    async fn close(&self, stream: Self::Stream) -> Result<()>;
}

/// Listener trait for server connections
#[async_trait]
pub trait Listener: Send + Sync {
    type Stream: AsyncRead + AsyncWrite + Send + Unpin + 'static;

    async fn bind(&self, addr: &str) -> Result<()>;
    async fn accept(&self) -> Result<Self::Stream>;
    fn local_addr(&self) -> Result<String>;
}

/// Unix socket transport (Linux/macOS)
#[cfg(unix)]
pub mod unix {
    use super::*;
    use std::os::unix::net::UnixStream as StdUnixStream;

    pub struct UnixSocketTransport {
        codec: FramedCodec<BincodeCodec>,
    }

    impl UnixSocketTransport {
        pub fn new() -> Self {
            Self {
                codec: FramedCodec::new(BincodeCodec),
            }
        }
    }

    #[async_trait]
    impl Transport for UnixSocketTransport {
        type Stream = UnixStream;

        async fn connect(&self, addr: &str) -> Result<Self::Stream> {
            Ok(UnixStream::connect(addr).await?)
        }

        async fn send(&self, stream: &mut Self::Stream, data: &[u8]) -> Result<()> {
            let framed = self.codec.encode_framed(&data)?;
            stream.write_all(&framed).await?;
            Ok(())
        }

        async fn receive(&self, stream: &mut Self::Stream) -> Result<Vec<u8>> {
            let mut len_buf = [0u8; 4];
            stream.read_exact(&mut len_buf).await?;
            let len = u32::from_be_bytes(len_buf) as usize;
            let mut buf = vec![0u8; len];
            stream.read_exact(&mut buf).await?;
            Ok(buf)
        }

        async fn close(&self, mut stream: Self::Stream) -> Result<()> {
            stream.shutdown().await?;
            Ok(())
        }
    }

    pub struct UnixSocketListener {
        listener: Option<UnixListener>,
        codec: FramedCodec<BincodeCodec>,
    }

    impl UnixSocketListener {
        pub fn new() -> Self {
            Self {
                listener: None,
                codec: FramedCodec::new(BincodeCodec),
            }
        }
    }

    #[async_trait]
    impl Listener for UnixSocketListener {
        type Stream = UnixStream;

        async fn bind(&self, addr: &str) -> Result<()> {
            // Remove any existing socket file
            let _ = std::fs::remove_file(addr);
            let listener = UnixListener::bind(addr)?;
            // Note: In real implementation, we'd store this in self.listener
            // For now, this is a simplified version
            Ok(())
        }

        async fn accept(&self) -> Result<Self::Stream> {
            // This would need the listener to be stored
            Err(anyhow::anyhow!("Not fully implemented"))
        }

        fn local_addr(&self) -> Result<String> {
            Ok("unix".to_string())
        }
    }
}

/// Named pipe transport (Windows)
#[cfg(windows)]
pub mod windows {
    use super::*;
    use tokio::net::windows::named_pipe::{ClientOptions, ServerOptions, NamedPipeClient, NamedPipeServer};

    pub struct NamedPipeTransport {
        codec: FramedCodec<BincodeCodec>,
    }

    impl NamedPipeTransport {
        pub fn new() -> Self {
            Self {
                codec: FramedCodec::new(BincodeCodec),
            }
        }
    }

    #[async_trait]
    impl Transport for NamedPipeTransport {
        type Stream = NamedPipeClient;

        async fn connect(&self, addr: &str) -> Result<Self::Stream> {
            let client = ClientOptions::new().open(addr)?;
            Ok(client)
        }

        async fn send(&self, stream: &mut Self::Stream, data: &[u8]) -> Result<()> {
            let framed = self.codec.encode_framed(&data)?;
            stream.write_all(&framed).await?;
            Ok(())
        }

        async fn receive(&self, stream: &mut Self::Stream) -> Result<Vec<u8>> {
            let mut len_buf = [0u8; 4];
            stream.read_exact(&mut len_buf).await?;
            let len = u32::from_be_bytes(len_buf) as usize;
            let mut buf = vec![0u8; len];
            stream.read_exact(&mut buf).await?;
            Ok(buf)
        }

        async fn close(&self, mut stream: Self::Stream) -> Result<()> {
            stream.shutdown().await?;
            Ok(())
        }
    }

    pub struct NamedPipeListener {
        server: Option<NamedPipeServer>,
        codec: FramedCodec<BincodeCodec>,
    }

    impl NamedPipeListener {
        pub fn new() -> Self {
            Self {
                server: None,
                codec: FramedCodec::new(BincodeCodec),
            }
        }
    }

    #[async_trait]
    impl Listener for NamedPipeListener {
        type Stream = NamedPipeServer;

        async fn bind(&self, addr: &str) -> Result<()> {
            let server = ServerOptions::new().create(addr)?;
            Ok(())
        }

        async fn accept(&self) -> Result<Self::Stream> {
            Err(anyhow::anyhow!("Not fully implemented"))
        }

        fn local_addr(&self) -> Result<String> {
            Ok("named_pipe".to_string())
        }
    }
}

/// WebSocket transport (cross-platform)
pub mod ws {
    use super::*;
    use tokio_tungstenite::{connect_async, accept_async, WebSocketStream};
    use tokio::net::TcpStream;
    use futures_util::{SinkExt, StreamExt};
    use tungstenite::Message;

    pub struct WebSocketTransport {
        codec: FramedCodec<BincodeCodec>,
    }

    impl WebSocketTransport {
        pub fn new() -> Self {
            Self {
                codec: FramedCodec::new(BincodeCodec),
            }
        }
    }

    #[async_trait]
    impl Transport for WebSocketTransport {
        type Stream = WebSocketStream<TcpStream>;

        async fn connect(&self, addr: &str) -> Result<Self::Stream> {
            let (ws_stream, _) = connect_async(addr).await?;
            Ok(ws_stream)
        }

        async fn send(&self, stream: &mut Self::Stream, data: &[u8]) -> Result<()> {
            let framed = self.codec.encode_framed(&data)?;
            stream.send(Message::Binary(framed.into())).await?;
            Ok(())
        }

        async fn receive(&self, stream: &mut Self::Stream) -> Result<Vec<u8>> {
            if let Some(msg) = stream.next().await {
                let msg = msg?;
                if let Message::Binary(data) = msg {
                    // Extract framed data
                    if data.len() >= 4 {
                        let len = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
                        if data.len() >= 4 + len {
                            return Ok(data[4..4 + len].to_vec());
                        }
                    }
                }
            }
            Err(anyhow::anyhow!("Invalid WebSocket message"))
        }

        async fn close(&self, mut stream: Self::Stream) -> Result<()> {
            stream.close(None).await?;
            Ok(())
        }
    }

    pub struct WebSocketListener {
        listener: Option<TcpListener>,
        codec: FramedCodec<BincodeCodec>,
    }

    impl WebSocketListener {
        pub fn new() -> Self {
            Self {
                listener: None,
                codec: FramedCodec::new(BincodeCodec),
            }
        }
    }

    #[async_trait]
    impl Listener for WebSocketListener {
        type Stream = WebSocketStream<TcpStream>;

        async fn bind(&self, addr: &str) -> Result<()> {
            let listener = TcpListener::bind(addr).await?;
            Ok(())
        }

        async fn accept(&self) -> Result<Self::Stream> {
            Err(anyhow::anyhow!("Not fully implemented"))
        }

        fn local_addr(&self) -> Result<String> {
            Ok("websocket".to_string())
        }
    }
}

/// Platform-specific transport factory
pub fn create_transport() -> Box<dyn Transport<Stream = Box<dyn AsyncRead + AsyncWrite + Send + Unpin>>> {
    #[cfg(unix)]
    {
        Box::new(unix::UnixSocketTransport::new())
    }
    #[cfg(windows)]
    {
        Box::new(windows::NamedPipeTransport::new())
    }
}

/// Platform-specific listener factory
pub fn create_listener() -> Box<dyn Listener<Stream = Box<dyn AsyncRead + AsyncWrite + Send + Unpin>>> {
    #[cfg(unix)]
    {
        Box::new(unix::UnixSocketListener::new())
    }
    #[cfg(windows)]
    {
        Box::new(windows::NamedPipeListener::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transport_creation() {
        let _transport = create_transport();
        let _listener = create_listener();
    }
}