//! Core domain traits for orca-rust

use async_trait::async_trait;
use crate::{Error, Result, WorktreeId, SessionId, TerminalId, AgentId, RepositoryId};
use std::path::PathBuf;

/// Worktree trait - represents a git worktree
#[async_trait]
pub trait Worktree: Send + Sync {
    fn id(&self) -> WorktreeId;
    fn path(&self) -> &PathBuf;
    fn repository_id(&self) -> RepositoryId;
    fn branch(&self) -> &str;
    async fn status(&self) -> Result<WorktreeStatus>;
    async fn create(&self, branch: &str, base: Option<&str>) -> Result<WorktreeId>;
    async fn delete(&self, force: bool) -> Result<()>;
    async fn switch(&self, branch: &str) -> Result<()>;
}

/// Worktree status information
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WorktreeStatus {
    pub is_clean: bool,
    pub ahead: usize,
    pub behind: usize,
    pub untracked_files: Vec<String>,
    pub modified_files: Vec<String>,
}

/// Session trait - represents an agent session in a worktree
#[async_trait]
pub trait Session: Send + Sync {
    fn id(&self) -> SessionId;
    fn worktree_id(&self) -> WorktreeId;
    fn agent_id(&self) -> AgentId;
    fn terminal_id(&self) -> Option<TerminalId>;
    fn state(&self) -> SessionState;
    async fn attach(&self) -> Result<()>;
    async fn detach(&self) -> Result<()>;
    async fn logs(&self, follow: bool) -> Result<Vec<String>>;
}

/// Session state
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SessionState {
    Created,
    Running,
    Paused,
    Completed,
    Failed,
    Terminated,
}

/// Terminal trait - represents a PTY terminal
#[async_trait]
pub trait Terminal: Send + Sync {
    fn id(&self) -> TerminalId;
    fn session_id(&self) -> SessionId;
    fn size(&self) -> TerminalSize;
    async fn resize(&self, size: TerminalSize) -> Result<()>;
    async fn write(&self, data: &[u8]) -> Result<()>;
    async fn read(&self) -> Result<Vec<u8>>;
    async fn kill(&self) -> Result<()>;
}

/// Terminal size
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TerminalSize {
    pub rows: u16,
    pub cols: u16,
}

impl Default for TerminalSize {
    fn default() -> Self {
        Self { rows: 24, cols: 80 }
    }
}

/// Agent trait - represents an AI agent process
#[async_trait]
pub trait Agent: Send + Sync {
    fn id(&self) -> AgentId;
    fn name(&self) -> &str;
    fn command(&self) -> &str;
    fn args(&self) -> &[String];
    fn env(&self) -> &std::collections::HashMap<String, String>;
    async fn launch(&self, worktree_id: WorktreeId) -> Result<SessionId>;
    async fn stop(&self, session_id: SessionId) -> Result<()>;
    async fn status(&self, session_id: SessionId) -> Result<AgentStatus>;
}

/// Agent status
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentStatus {
    pub is_running: bool,
    pub pid: Option<u32>,
    pub cpu_usage: Option<f32>,
    pub memory_usage: Option<u64>,
}

/// Repository trait - represents a git repository
#[async_trait]
pub trait Repository: Send + Sync {
    fn id(&self) -> RepositoryId;
    fn path(&self) -> &PathBuf;
    fn url(&self) -> Option<&str>;
    async fn worktrees(&self) -> Result<Vec<WorktreeId>>;
    async fn discover(&self) -> Result<Vec<RepositoryId>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_size_default() {
        let size = TerminalSize::default();
        assert_eq!(size.rows, 24);
        assert_eq!(size.cols, 80);
    }

    #[test]
    fn test_session_state_serialization() {
        let state = SessionState::Running;
        let json = serde_json::to_string(&state).unwrap();
        let deserialized: SessionState = serde_json::from_str(&json).unwrap();
        assert_eq!(state, deserialized);
    }
}