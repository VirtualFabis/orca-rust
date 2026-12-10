//! Terminal management with portable-pty integration

use orca_core::{Result, TerminalId, SessionId, TerminalSize};
use orca_terminal::{PtyManager, TerminalBuffer};
use sqlx::SqlitePool;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tracing::{info, debug, warn};
use chrono::Utc;
use async_trait::async_trait;

/// Terminal record in database
#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct TerminalRecord {
    pub id: String,
    pub session_id: String,
    pub rows: i64,
    pub cols: i64,
    pub shell: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Terminal manager
pub struct TerminalManager {
    config: orca_core::Config,
    pool: Option<Arc<SqlitePool>>,
    pty_manager: Option<Arc<PtyManager>>,
    terminals: Arc<RwLock<HashMap<TerminalId, TerminalInstance>>>,
}

struct TerminalInstance {
    id: TerminalId,
    session_id: SessionId,
    pty: orca_terminal::PtyHandle,
    buffer: Arc<Mutex<TerminalBuffer>>,
    size: TerminalSize,
}

use std::sync::Mutex;

impl TerminalManager {
    pub fn new(config: orca_core::Config) -> Result<Self> {
        Ok(Self { 
            config, 
            pool: None,
            pty_manager: None,
            terminals: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub async fn init(&mut self, pool: &SqlitePool) -> Result<()> {
        self.pool = Some(Arc::new(pool.clone()));
        self.pty_manager = Some(Arc::new(PtyManager::new()?));
        Ok(())
    }

    /// Create a new terminal for a session
    pub async fn create(&self, session_id: SessionId, size: TerminalSize) -> Result<TerminalId> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        let pty_manager = self.pty_manager.as_ref().ok_or_else(|| anyhow::anyhow!("PTY manager not initialized"))?;
        
        let terminal_id = TerminalId::new();
        let now = Utc::now().to_rfc3339();
        
        // Get shell from config
        let shell = self.config.terminal.shell.clone();
        let shell_args = self.config.terminal.shell_args.clone();
        
        // Spawn PTY
        let pty = pty_manager.spawn(&shell, &shell_args, size.into())?;
        let buffer = Arc::new(Mutex::new(TerminalBuffer::new(self.config.terminal.scrollback_lines)));
        
        // Start reading from PTY in background
        let buffer_clone = buffer.clone();
        let mut reader = pty.reader();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 4096];
            loop {
                match reader.read(&mut buf).await {
                    Ok(0) => break, // EOF
                    Ok(n) => {
                        let mut buffer = buffer_clone.lock().unwrap();
                        buffer.write(&buf[..n]);
                    }
                    Err(e) => {
                        warn!("PTY read error: {}", e);
                        break;
                    }
                }
            }
        });
        
        // Store terminal instance
        let instance = TerminalInstance {
            id: terminal_id,
            session_id,
            pty,
            buffer,
            size,
        };
        self.terminals.write().await.insert(terminal_id, instance);
        
        // Insert into database
        sqlx::query!(
            r#"INSERT INTO terminals (id, session_id, rows, cols, shell, status, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, 'active', ?, ?)"#,
            terminal_id.as_str(),
            session_id.as_str(),
            size.rows as i64,
            size.cols as i64,
            shell,
            now,
            now
        )
        .execute(pool.as_ref())
        .await?;
        
        info!("Created terminal {} for session {}", terminal_id, session_id);
        Ok(terminal_id)
    }

    /// Resize a terminal
    pub async fn resize(&self, id: TerminalId, size: TerminalSize) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        // Resize PTY
        if let Some(instance) = self.terminals.write().await.get_mut(&id) {
            instance.pty.resize(size.into())?;
            instance.size = size;
        }
        
        // Resize buffer
        // Buffer resize would be handled by the terminal buffer implementation
        
        // Update database
        sqlx::query!(
            "UPDATE terminals SET rows = ?, cols = ?, updated_at = ? WHERE id = ?",
            size.rows as i64,
            size.cols as i64,
            Utc::now().to_rfc3339(),
            id.as_str()
        )
        .execute(pool.as_ref())
        .await?;
        
        debug!("Resized terminal {} to {}x{}", id, size.cols, size.rows);
        Ok(())
    }

    /// Write to terminal
    pub async fn write(&self, id: TerminalId, data: &[u8]) -> Result<()> {
        if let Some(instance) = self.terminals.read().await.get(&id) {
            instance.pty.writer().write_all(data).await?;
        } else {
            return Err(anyhow::anyhow!("Terminal not found: {}", id).into());
        }
        Ok(())
    }

    /// Read from terminal buffer
    pub async fn read(&self, id: TerminalId) -> Result<Vec<u8>> {
        if let Some(instance) = self.terminals.read().await.get(&id) {
            let buffer = instance.buffer.lock().unwrap();
            Ok(buffer.read_all())
        } else {
            Err(anyhow::anyhow!("Terminal not found: {}", id).into())
        }
    }

    /// Kill a terminal
    pub async fn kill(&self, id: TerminalId) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        if let Some(instance) = self.terminals.write().await.remove(&id) {
            instance.pty.kill()?;
        }
        
        sqlx::query!(
            "UPDATE terminals SET status = 'killed', updated_at = ? WHERE id = ?",
            Utc::now().to_rfc3339(),
            id.as_str()
        )
        .execute(pool.as_ref())
        .await?;
        
        info!("Killed terminal {}", id);
        Ok(())
    }

    /// List terminals, optionally filtered by session
    pub async fn list(&self, session_id: Option<SessionId>) -> Result<Vec<TerminalRecord>> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let terminals = if let Some(session_id) = session_id {
            sqlx::query_as!(
                TerminalRecord,
                r#"SELECT id, session_id, rows, cols, shell, status, created_at, updated_at
                   FROM terminals WHERE session_id = ?"#,
                session_id.as_str()
            )
            .fetch_all(pool.as_ref())
            .await?
        } else {
            sqlx::query_as!(
                TerminalRecord,
                r#"SELECT id, session_id, rows, cols, shell, status, created_at, updated_at
                   FROM terminals"#
            )
            .fetch_all(pool.as_ref())
            .await?
        };
        
        Ok(terminals)
    }

    /// Get terminal info
    pub async fn get(&self, id: TerminalId) -> Result<TerminalRecord> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let terminal = sqlx::query_as!(
            TerminalRecord,
            r#"SELECT id, session_id, rows, cols, shell, status, created_at, updated_at
               FROM terminals WHERE id = ?"#,
            id.as_str()
        )
        .fetch_one(pool.as_ref())
        .await?;
        
        Ok(terminal)
    }

    /// Get terminal size
    pub fn size(&self, id: TerminalId) -> Option<TerminalSize> {
        // This would need to be async in real implementation
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_terminal_manager_creation() {
        let config = orca_core::Config::default();
        let manager = TerminalManager::new(config);
        assert!(manager.is_ok());
    }
}