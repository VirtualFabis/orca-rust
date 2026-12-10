//! SSH connection pool with russh

use orca_core::{Result, TerminalId};
use orca_ssh::SshClient;
use sqlx::SqlitePool;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tracing::{info, debug, warn};
use chrono::Utc;
use async_trait::async_trait;
use russh::keys::key::PrivateKey;
use russh::client::Handle;
use std::time::Duration;
use tokio::time::interval;

/// SSH connection info
#[derive(Debug, Clone)]
pub struct SshConnection {
    pub id: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key_fingerprint: String,
    pub handle: Handle,
    pub last_used: chrono::DateTime<chrono::Utc>,
    pub session_id: Option<String>, // For shell sessions
}

/// SSH connection pool key
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct PoolKey {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key_fingerprint: String,
}

/// SSH connection pool
pub struct SshConnectionPool {
    config: orca_core::Config,
    pool: Option<Arc<SqlitePool>>,
    connections: Arc<RwLock<HashMap<String, SshConnection>>>,
    max_per_host: usize,
    idle_timeout: Duration,
}

impl SshConnectionPool {
    pub fn new(config: orca_core::Config) -> Result<Self> {
        Ok(Self { 
            config, 
            pool: None,
            connections: Arc::new(RwLock::new(HashMap::new())),
            max_per_host: 5,
            idle_timeout: Duration::from_secs(300), // 5 minutes
        })
    }

    pub async fn init(&mut self, pool: &SqlitePool) -> Result<()> {
        self.pool = Some(Arc::new(pool.clone()));
        // Start keepalive task
        self.start_keepalive().await;
        Ok(())
    }

    async fn start_keepalive(&self) {
        let connections = self.connections.clone();
        let idle_timeout = self.idle_timeout;
        
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(30));
            loop {
                interval.tick().await;
                
                let mut conns = connections.write().await;
                let now = Utc::now();
                let to_remove: Vec<String> = conns.iter()
                    .filter(|(_, conn)| {
                        now.signed_duration_since(conn.last_used).to_std().unwrap_or(Duration::MAX) > idle_timeout
                    })
                    .map(|(id, _)| id.clone())
                    .collect();
                
                for id in to_remove {
                    if let Some(conn) = conns.remove(&id) {
                        debug!("Removing idle SSH connection {}", id);
                        // Connection will be dropped and closed
                    }
                }
            }
        });
    }

    /// Connect to SSH server
    pub async fn connect(&self, host: &str, port: u16, user: &str, key_path: Option<&str>) -> Result<String> {
        let key_fingerprint = self.get_key_fingerprint(key_path).await?;
        let pool_key = PoolKey {
            host: host.to_string(),
            port,
            user: user.to_string(),
            key_fingerprint: key_fingerprint.clone(),
        };
        
        let conn_id = format!("{}-{}-{}-{}", host, port, user, uuid::Uuid::new_v4().simple());
        
        // Check if we have an existing connection
        let mut conns = self.connections.write().await;
        let existing: Vec<_> = conns.iter()
            .filter(|(_, c)| {
                c.host == host && c.port == port && c.user == user && c.key_fingerprint == key_fingerprint
            })
            .map(|(id, _)| id.clone())
            .collect();
        
        if !existing.is_empty() && existing.len() < self.max_per_host {
            // Reuse existing connection
            let conn = conns.get_mut(&existing[0]).unwrap();
            conn.last_used = Utc::now();
            info!("Reused SSH connection {}", existing[0]);
            return Ok(existing[0]);
        }
        
        if existing.len() >= self.max_per_host {
            return Err(anyhow::anyhow!("Max connections per host reached").into());
        }
        
        // Create new connection
        let client = SshClient::new();
        let handle = client.connect(host, port, user, key_path).await?;
        
        let connection = SshConnection {
            id: conn_id.clone(),
            host: host.to_string(),
            port,
            user: user.to_string(),
            key_fingerprint,
            handle,
            last_used: Utc::now(),
            session_id: None,
        };
        
        conns.insert(conn_id.clone(), connection);
        info!("Created new SSH connection {}", conn_id);
        Ok(conn_id)
    }

    /// Execute command on SSH connection
    pub async fn exec(&self, connection_id: &str, command: &str) -> Result<String> {
        let mut conns = self.connections.write().await;
        
        let conn = conns.get_mut(connection_id)
            .ok_or_else(|| anyhow::anyhow!("Connection not found: {}", connection_id))?;
        
        conn.last_used = Utc::now();
        let output = conn.handle.exec(command).await?;
        Ok(output)
    }

    /// Open shell on SSH connection
    pub async fn shell(&self, connection_id: &str) -> Result<TerminalId> {
        let mut conns = self.connections.write().await;
        
        let conn = conns.get_mut(connection_id)
            .ok_or_else(|| anyhow::anyhow!("Connection not found: {}", connection_id))?;
        
        conn.last_used = Utc::now();
        let term_id = TerminalId::new();
        conn.session_id = Some(term_id.as_str().to_string());
        
        // In real implementation, would bridge SSH channel to terminal manager
        // For now, return terminal ID
        Ok(term_id)
    }

    /// Create SSH tunnel
    pub async fn tunnel(&self, connection_id: &str, local_port: u16, remote_host: &str, remote_port: u16) -> Result<()> {
        let mut conns = self.connections.write().await;
        
        let conn = conns.get_mut(connection_id)
            .ok_or_else(|| anyhow::anyhow!("Connection not found: {}", connection_id))?;
        
        conn.last_used = Utc::now();
        conn.handle.tunnel(local_port, remote_host, remote_port).await?;
        Ok(())
    }

    /// Disconnect SSH connection
    pub async fn disconnect(&self, connection_id: &str) -> Result<()> {
        let mut conns = self.connections.write().await;
        
        if let Some(conn) = conns.remove(connection_id) {
            conn.handle.disconnect().await?;
            info!("Disconnected SSH connection {}", connection_id);
        }
        Ok(())
    }

    async fn get_key_fingerprint(&self, key_path: Option<&str>) -> Result<String> {
        // In real implementation, would compute fingerprint from key
        Ok(key_path.unwrap_or("default").to_string())
    }

    /// List active connections
    pub async fn list(&self) -> Vec<SshConnection> {
        let conns = self.connections.read().await;
        conns.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ssh_pool_creation() {
        let config = orca_core::Config::default();
        let pool = SshConnectionPool::new(config);
        assert!(pool.is_ok());
    }
}