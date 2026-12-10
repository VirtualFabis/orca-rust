//! Session management with SQLite persistence

use orca_core::{Result, SessionId, WorktreeId, AgentId, SessionState, TerminalId};
use sqlx::SqlitePool;
use std::sync::Arc;
use tracing::{info, debug};
use chrono::Utc;
use async_trait::async_trait;

/// Session record in database
#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct SessionRecord {
    pub id: String,
    pub worktree_id: String,
    pub agent_id: String,
    pub terminal_id: Option<String>,
    pub state: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Session manager
pub struct SessionManager {
    config: orca_core::Config,
    pool: Option<Arc<SqlitePool>>,
}

impl SessionManager {
    pub fn new(config: orca_core::Config) -> Result<Self> {
        Ok(Self { config, pool: None })
    }

    pub async fn init(&mut self, pool: &SqlitePool) -> Result<()> {
        self.pool = Some(Arc::new(pool.clone()));
        Ok(())
    }

    /// Create a new session
    pub async fn create(&self, worktree_id: WorktreeId, agent_id: AgentId) -> Result<SessionId> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let session_id = SessionId::new();
        let now = Utc::now().to_rfc3339();
        
        sqlx::query!(
            r#"INSERT INTO sessions (id, worktree_id, agent_id, terminal_id, state, created_at, updated_at)
               VALUES (?, ?, ?, NULL, 'created', ?, ?)"#,
            session_id.as_str(),
            worktree_id.as_str(),
            agent_id.as_str(),
            now,
            now
        )
        .execute(pool.as_ref())
        .await?;
        
        info!("Created session {} for worktree {} with agent {}", session_id, worktree_id, agent_id);
        Ok(session_id)
    }

    /// Attach to a session
    pub async fn attach(&self, id: SessionId) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        sqlx::query!(
            "UPDATE sessions SET state = 'running', updated_at = ? WHERE id = ?",
            Utc::now().to_rfc3339(),
            id.as_str()
        )
        .execute(pool.as_ref())
        .await?;
        
        info!("Attached to session {}", id);
        Ok(())
    }

    /// Detach from a session
    pub async fn detach(&self, id: SessionId) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        sqlx::query!(
            "UPDATE sessions SET state = 'paused', updated_at = ? WHERE id = ?",
            Utc::now().to_rfc3339(),
            id.as_str()
        )
        .execute(pool.as_ref())
        .await?;
        
        info!("Detached from session {}", id);
        Ok(())
    }

    /// Get session logs
    pub async fn logs(&self, id: SessionId, follow: bool) -> Result<Vec<String>> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let session = self.get(id).await?;
        
        // If there's a terminal, read from terminal buffer
        if let Some(term_id) = session.terminal_id {
            // In real implementation, would read from terminal manager
            // For now, return placeholder
            return Ok(vec!["Session logs would be here".to_string()]);
        }
        
        Ok(vec![])
    }

    /// List sessions, optionally filtered by worktree
    pub async fn list(&self, worktree_id: Option<WorktreeId>) -> Result<Vec<SessionRecord>> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let sessions = if let Some(worktree_id) = worktree_id {
            sqlx::query_as!(
                SessionRecord,
                r#"SELECT id, worktree_id, agent_id, terminal_id, state, created_at, updated_at
                   FROM sessions WHERE worktree_id = ?"#,
                worktree_id.as_str()
            )
            .fetch_all(pool.as_ref())
            .await?
        } else {
            sqlx::query_as!(
                SessionRecord,
                r#"SELECT id, worktree_id, agent_id, terminal_id, state, created_at, updated_at
                   FROM sessions"#
            )
            .fetch_all(pool.as_ref())
            .await?
        };
        
        Ok(sessions)
    }

    /// Get a specific session
    pub async fn get(&self, id: SessionId) -> Result<SessionRecord> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let session = sqlx::query_as!(
            SessionRecord,
            r#"SELECT id, worktree_id, agent_id, terminal_id, state, created_at, updated_at
               FROM sessions WHERE id = ?"#,
            id.as_str()
        )
        .fetch_one(pool.as_ref())
        .await?;
        
        Ok(session)
    }

    /// Set terminal for session
    pub async fn set_terminal(&self, session_id: SessionId, terminal_id: TerminalId) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        sqlx::query!(
            "UPDATE sessions SET terminal_id = ?, updated_at = ? WHERE id = ?",
            terminal_id.as_str(),
            Utc::now().to_rfc3339(),
            session_id.as_str()
        )
        .execute(pool.as_ref())
        .await?;
        
        Ok(())
    }

    /// Update session state
    pub async fn set_state(&self, id: SessionId, state: SessionState) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let state_str = match state {
            SessionState::Created => "created",
            SessionState::Running => "running",
            SessionState::Paused => "paused",
            SessionState::Completed => "completed",
            SessionState::Failed => "failed",
            SessionState::Terminated => "terminated",
        };
        
        sqlx::query!(
            "UPDATE sessions SET state = ?, updated_at = ? WHERE id = ?",
            state_str,
            Utc::now().to_rfc3339(),
            id.as_str()
        )
        .execute(pool.as_ref())
        .await?;
        
        Ok(())
    }

    /// Terminate a session
    pub async fn terminate(&self, id: SessionId) -> Result<()> {
        self.set_state(id, SessionState::Terminated).await?;
        info!("Terminated session {}", id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_session_manager_creation() {
        let config = orca_core::Config::default();
        let manager = SessionManager::new(config);
        assert!(manager.is_ok());
    }
}