//! Agent manager

use orca_core::{Result, AgentId, SessionId, WorktreeId, AgentStatus};

/// Agent manager
pub struct AgentManager {
    agents: std::collections::HashMap<String, AgentInfo>,
}

struct AgentInfo {
    id: AgentId,
    name: String,
    command: String,
    args: Vec<String>,
}

impl AgentManager {
    pub fn new() -> Self {
        Self { agents: std::collections::HashMap::new() }
    }

    pub async fn launch(&self, agent_name: &str, worktree_id: WorktreeId) -> Result<SessionId> {
        // TODO: Implement agent launch
        Ok(SessionId::new())
    }

    pub async fn stop(&self, session_id: SessionId) -> Result<()> {
        // TODO: Implement agent stop
        Ok(())
    }

    pub async fn status(&self, session_id: SessionId) -> Result<AgentStatus> {
        // TODO: Implement status
        Ok(AgentStatus {
            is_running: false,
            pid: None,
            cpu_usage: None,
            memory_usage: None,
        })
    }
}

impl Default for AgentManager {
    fn default() -> Self {
        Self::new()
    }
}