//! Agent management

use orca_core::{Result, AgentId, SessionId, WorktreeId, AgentStatus};
use sqlx::SqlitePool;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tracing::{info, debug};
use chrono::Utc;
use async_trait::async_trait;

/// Agent info for listing
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentInfo {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
}

/// Account info for agents
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AccountInfo {
    pub name: String,
    pub email: String,
    pub provider: String,
}

/// Agent manager
pub struct AgentManager {
    config: orca_core::Config,
    pool: Option<Arc<SqlitePool>>,
    running_sessions: Arc<RwLock<HashMap<SessionId, AgentProcess>>>,
}

struct AgentProcess {
    session_id: SessionId,
    agent_name: String,
    child: Option<tokio::process::Child>,
}

impl AgentManager {
    pub fn new(config: orca_core::Config) -> Result<Self> {
        Ok(Self { 
            config, 
            pool: None,
            running_sessions: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub async fn init(&mut self, pool: &SqlitePool) -> Result<()> {
        self.pool = Some(Arc::new(pool.clone()));
        Ok(())
    }

    /// Launch an agent
    pub async fn launch(&self, agent_name: &str, worktree_id: WorktreeId, args: Vec<String>) -> Result<SessionId> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        // Get agent config
        let agent_config = self.config.agents.agents.get(agent_name)
            .ok_or_else(|| anyhow::anyhow!("Agent not found: {}", agent_name))?;
        
        let session_id = SessionId::new();
        let now = Utc::now().to_rfc3339();
        
        // Get worktree path
        let worktree = sqlx::query!("SELECT path FROM worktrees WHERE id = ?", worktree_id.as_str())
            .fetch_one(pool.as_ref())
            .await?;
        
        let worktree_path = std::path::PathBuf::from(&worktree.path);
        
        // Build command
        let mut cmd = tokio::process::Command::new(&agent_config.command);
        cmd.args(&agent_config.args);
        cmd.args(&args);
        cmd.current_dir(&worktree_path);
        
        // Set environment variables
        for (key, value) in &agent_config.env {
            cmd.env(key, value);
        }
        
        // Spawn process
        let mut child = cmd.spawn()?;
        let pid = child.id();
        
        // Store running process
        let process = AgentProcess {
            session_id,
            agent_name: agent_name.to_string(),
            child: Some(child),
        };
        self.running_sessions.write().await.insert(session_id, process);
        
        // Store in database
        sqlx::query!(
            r#"INSERT INTO agents (id, session_id, agent_name, pid, status, created_at, updated_at)
               VALUES (?, ?, ?, ?, 'running', ?, ?)"#,
            AgentId::new().as_str(),
            session_id.as_str(),
            agent_name,
            pid.unwrap_or(0) as i64,
            now,
            now
        )
        .execute(pool.as_ref())
        .await?;
        
        info!("Launched agent {} in session {} (pid: {:?})", agent_name, session_id, pid);
        Ok(session_id)
    }

    /// List available agents
    pub async fn list(&self) -> Result<Vec<AgentInfo>> {
        let agents: Vec<AgentInfo> = self.config.agents.agents.iter()
            .map(|(name, config)| AgentInfo {
                name: name.clone(),
                command: config.command.clone(),
                args: config.args.clone(),
                env: config.env.clone(),
            })
            .collect();
        Ok(agents)
    }

    /// Stop an agent
    pub async fn stop(&self, session_id: SessionId) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        if let Some(mut process) = self.running_sessions.write().await.remove(&session_id) {
            if let Some(mut child) = process.child.take() {
                child.kill().await?;
            }
        }
        
        // Update database
        sqlx::query!(
            "UPDATE agents SET status = 'stopped', updated_at = ? WHERE session_id = ?",
            Utc::now().to_rfc3339(),
            session_id.as_str()
        )
        .execute(pool.as_ref())
        .await?;
        
        info!("Stopped agent in session {}", session_id);
        Ok(())
    }

    /// Get agent status
    pub async fn status(&self, session_id: SessionId) -> Result<AgentStatus> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let agent = sqlx::query!(
            "SELECT pid, status FROM agents WHERE session_id = ?",
            session_id.as_str()
        )
        .fetch_optional(pool.as_ref())
        .await?;
        
        if let Some(agent) = agent {
            let is_running = agent.status == "running";
            Ok(AgentStatus {
                is_running,
                pid: if agent.pid > 0 { Some(agent.pid as u32) } else { None },
                cpu_usage: None, // Would need system monitoring
                memory_usage: None,
            })
        } else {
            Ok(AgentStatus {
                is_running: false,
                pid: None,
                cpu_usage: None,
                memory_usage: None,
            })
        }
    }

    /// List agent accounts (for auth)
    pub async fn accounts(&self, agent_name: &str) -> Result<Vec<AccountInfo>> {
        // In real implementation, would query agent-specific auth
        // For now, return empty
        Ok(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_agent_manager_creation() {
        let config = orca_core::Config::default();
        let manager = AgentManager::new(config);
        assert!(manager.is_ok());
    }
}