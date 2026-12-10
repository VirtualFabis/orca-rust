//! SSH client with russh

use orca_core::Result;
use russh::client::{Config as RusshConfig, Handle};
use russh::keys::key::PrivateKey;
use russh::keys::{load_secret_key, PublicKey};
use russh::Channel;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tracing::{info, debug, warn};
use async_trait::async_trait;

/// SSH configuration
#[derive(Debug, Clone)]
pub struct SshConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key_path: Option<String>,
    pub known_hosts_path: Option<String>,
    pub timeout: Duration,
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 22,
            user: "root".to_string(),
            key_path: None,
            known_hosts_path: None,
            timeout: Duration::from_secs(30),
        }
    }
}

/// SSH connection handle
pub struct SshConnection {
    handle: Handle<Client>,
    config: SshConfig,
}

/// SSH client
pub struct SshClient {
    config: SshConfig,
    connection: Option<Arc<Mutex<SshConnection>>>,
}

impl SshClient {
    pub fn new() -> Self {
        Self { config: SshConfig::default(), connection: None }
    }

    pub fn with_config(config: SshConfig) -> Self {
        Self { config, connection: None }
    }

    /// Connect to SSH server
    pub async fn connect(&mut self, host: &str, port: u16, user: &str, key_path: Option<&str>) -> Result<String> {
        self.config.host = host.to_string();
        self.config.port = port;
        self.config.user = user.to_string();
        self.config.key_path = key_path.map(|s| s.to_string());

        let russh_config = self.build_russh_config().await?;
        let client = Client::new();
        
        let handle = russh::client::connect(russh_config, (host, port), client).await?;
        
        // Authenticate
        self.authenticate(&handle).await?;
        
        let connection = SshConnection {
            handle,
            config: self.config.clone(),
        };
        
        let conn_id = format!("{}-{}-{}", host, port, uuid::Uuid::new_v4().simple());
        self.connection = Some(Arc::new(Mutex::new(connection)));
        
        info!("Connected to {}@{}", user, host);
        Ok(conn_id)
    }

    async fn build_russh_config(&self) -> Result<Arc<RusshConfig>> {
        let mut config = RusshConfig::default();
        config.connection_timeout = Some(self.config.timeout);
        config.keepalive_interval = Some(Duration::from_secs(30));
        
        // Load known hosts if specified
        if let Some(path) = &self.config.known_hosts_path {
            // config.load_known_hosts(path).await?;
        }
        
        Ok(Arc::new(config))
    }

    async fn authenticate(&self, handle: &Handle<Client>) -> Result<()> {
        // Try SSH agent first
        if let Ok(agent) = russh::client::ssh_agent().await {
            let keys = agent.request_identities().await?;
            for key in keys {
                if handle.authenticate_publickey(self.config.user.clone(), key).await? {
                    return Ok(());
                }
            }
        }

        // Try key file
        if let Some(key_path) = &self.config.key_path {
            let key = load_secret_key(Path::new(key_path), None)?;
            if handle.authenticate_publickey(self.config.user.clone(), key).await? {
                return Ok(());
            }
        }

        // Try default key locations
        let default_keys = [
            dirs::home_dir().map(|h| h.join(".ssh/id_rsa")),
            dirs::home_dir().map(|h| h.join(".ssh/id_ed25519")),
            dirs::home_dir().map(|h| h.join(".ssh/id_ecdsa")),
        ];

        for key_path in default_keys.flatten() {
            if key_path.exists() {
                if let Ok(key) = load_secret_key(&key_path, None) {
                    if handle.authenticate_publickey(self.config.user.clone(), key).await? {
                        return Ok(());
                    }
                }
            }
        }

        Err(anyhow::anyhow!("Authentication failed").into())
    }

    /// Execute a command
    pub async fn exec(&self, command: &str) -> Result<String> {
        let conn = self.connection.as_ref().ok_or_else(|| anyhow::anyhow!("Not connected"))?;
        let mut conn = conn.lock().await;
        
        let mut channel = conn.handle.channel_open_session().await?;
        channel.exec(true, command).await?;
        
        let mut output = String::new();
        let mut stderr = String::new();
        
        while let Some(msg) = channel.wait().await {
            match msg {
                russh::ChannelMsg::Data { data } => {
                    output.push_str(&String::from_utf8_lossy(&data));
                }
                russh::ChannelMsg::ExtendedData { data, ext: 1 } => {
                    stderr.push_str(&String::from_utf8_lossy(&data));
                }
                russh::ChannelMsg::ExitStatus { exit_status } => {
                    if exit_status != 0 && !stderr.is_empty() {
                        return Err(anyhow::anyhow!("Command failed: {}", stderr).into());
                    }
                    break;
                }
                _ => {}
            }
        }
        
        Ok(output)
    }

    /// Open a shell session
    pub async fn shell(&self) -> Result<Handle<Client>> {
        let conn = self.connection.as_ref().ok_or_else(|| anyhow::anyhow!("Not connected"))?;
        let conn = conn.lock().await;
        
        let mut channel = conn.handle.channel_open_session().await?;
        channel.request_pty(true, "xterm-256color", 80, 24, 0, 0, &[]).await?;
        channel.shell(true).await?;
        
        Ok(conn.handle.clone())
    }

    /// Create a tunnel
    pub async fn tunnel(&self, local_port: u16, remote_host: &str, remote_port: u16) -> Result<()> {
        let conn = self.connection.as_ref().ok_or_else(|| anyhow::anyhow!("Not connected"))?;
        let conn = conn.lock().await;
        
        conn.handle.tcpip_forward(local_port, remote_host, remote_port).await?;
        Ok(())
    }

    /// Disconnect
    pub async fn disconnect(&mut self) -> Result<()> {
        if let Some(conn) = self.connection.take() {
            let conn = conn.lock().await;
            conn.handle.disconnect(russh::Disconnect::ByApplication, "Client disconnect", "en").await?;
        }
        Ok(())
    }
}

impl Default for SshClient {
    fn default() -> Self {
        Self::new()
    }
}

/// SSH client handler for russh
struct Client;

impl russh::client::Handler for Client {
    type Error = anyhow::Error;

    async fn check_server_key(&mut self, _key: &PublicKey) -> Result<bool, Self::Error> {
        // In production, would verify against known hosts
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ssh_client_creation() {
        let client = SshClient::new();
        // Just test creation
    }
}