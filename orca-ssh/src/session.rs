//! SSH session handling

use orca_core::Result;
use russh::client::Handle;
use russh::Channel;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, debug};

/// SSH session for interactive use
pub struct SshSession {
    handle: Handle<crate::client::Client>,
    channel: Option<Channel>,
}

impl SshSession {
    pub fn new(handle: Handle<crate::client::Client>) -> Self {
        Self { handle, channel: None }
    }

    /// Request a PTY
    pub async fn request_pty(&mut self, term: &str, cols: u32, rows: u32) -> Result<()> {
        let mut channel = self.handle.channel_open_session().await?;
        channel.request_pty(true, term, cols, rows, 0, 0, &[]).await?;
        self.channel = Some(channel);
        Ok(())
    }

    /// Start shell
    pub async fn shell(&mut self) -> Result<()> {
        if let Some(channel) = &mut self.channel {
            channel.shell(true).await?;
        }
        Ok(())
    }

    /// Write to session
    pub async fn write(&mut self, data: &[u8]) -> Result<()> {
        if let Some(channel) = &mut self.channel {
            channel.data(data).await?;
        }
        Ok(())
    }

    /// Read from session
    pub async fn read(&mut self) -> Result<Vec<u8>> {
        if let Some(channel) = &mut self.channel {
            while let Some(msg) = channel.wait().await {
                match msg {
                    russh::ChannelMsg::Data { data } => {
                        return Ok(data);
                    }
                    russh::ChannelMsg::ExtendedData { data, .. } => {
                        return Ok(data);
                    }
                    russh::ChannelMsg::ExitStatus { .. } => {
                        return Ok(Vec::new());
                    }
                    _ => {}
                }
            }
        }
        Ok(Vec::new())
    }

    /// Resize PTY
    pub async fn resize(&mut self, cols: u32, rows: u32) -> Result<()> {
        if let Some(channel) = &mut self.channel {
            channel.window_change(rows, cols, 0, 0).await?;
        }
        Ok(())
    }

    /// Close session
    pub async fn close(&mut self) -> Result<()> {
        if let Some(channel) = self.channel.take() {
            channel.close().await?;
        }
        Ok(())
    }
}

/// SSH session manager for pooling
pub struct SshSessionManager {
    sessions: Arc<Mutex<std::collections::HashMap<String, SshSession>>>,
}

impl SshSessionManager {
    pub fn new() -> Self {
        Self { sessions: Arc::new(Mutex::new(std::collections::HashMap::new())) }
    }

    pub async fn create(&self, id: String, handle: Handle<crate::client::Client>) -> Result<()> {
        let session = SshSession::new(handle);
        self.sessions.lock().await.insert(id, session);
        Ok(())
    }

    pub async fn get(&self, id: &str) -> Option<SshSession> {
        self.sessions.lock().await.remove(id)
    }

    pub async fn remove(&self, id: &str) -> Result<()> {
        self.sessions.lock().await.remove(id);
        Ok(())
    }
}

impl Default for SshSessionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_manager_creation() {
        let manager = SshSessionManager::new();
        // Just test creation
    }
}