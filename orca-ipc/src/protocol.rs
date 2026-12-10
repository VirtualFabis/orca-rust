//! IPC protocol definitions

use crate::Error as IpcError;
use orca_core::{WorktreeId, SessionId, TerminalId, AgentId, RepositoryId, Result as CoreResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Main request enum with method namespaces
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method")]
pub enum Request {
    // Worktree operations
    #[serde(rename = "worktree.create")]
    WorktreeCreate { branch: String, base: Option<String>, repo_id: RepositoryId },
    #[serde(rename = "worktree.list")]
    WorktreeList { repo_id: Option<RepositoryId> },
    #[serde(rename = "worktree.get")]
    WorktreeGet { id: WorktreeId },
    #[serde(rename = "worktree.delete")]
    WorktreeDelete { id: WorktreeId, force: bool },
    #[serde(rename = "worktree.switch")]
    WorktreeSwitch { id: WorktreeId, branch: String },
    #[serde(rename = "worktree.status")]
    WorktreeStatus { id: WorktreeId },
    #[serde(rename = "worktree.prune")]
    WorktreePrune { repo_id: RepositoryId },

    // Terminal operations
    #[serde(rename = "terminal.create")]
    TerminalCreate { session_id: SessionId, size: TerminalSize },
    #[serde(rename = "terminal.resize")]
    TerminalResize { id: TerminalId, size: TerminalSize },
    #[serde(rename = "terminal.write")]
    TerminalWrite { id: TerminalId, data: Vec<u8> },
    #[serde(rename = "terminal.read")]
    TerminalRead { id: TerminalId },
    #[serde(rename = "terminal.kill")]
    TerminalKill { id: TerminalId },
    #[serde(rename = "terminal.list")]
    TerminalList { session_id: Option<SessionId> },

    // Agent operations
    #[serde(rename = "agent.launch")]
    AgentLaunch { agent_name: String, worktree_id: WorktreeId, args: Vec<String> },
    #[serde(rename = "agent.list")]
    AgentList,
    #[serde(rename = "agent.stop")]
    AgentStop { session_id: SessionId },
    #[serde(rename = "agent.status")]
    AgentStatus { session_id: SessionId },
    #[serde(rename = "agent.accounts")]
    AgentAccounts { agent_name: String },

    // Session operations
    #[serde(rename = "session.create")]
    SessionCreate { worktree_id: WorktreeId, agent_id: AgentId },
    #[serde(rename = "session.attach")]
    SessionAttach { id: SessionId },
    #[serde(rename = "session.detach")]
    SessionDetach { id: SessionId },
    #[serde(rename = "session.logs")]
    SessionLogs { id: SessionId, follow: bool },
    #[serde(rename = "session.list")]
    SessionList { worktree_id: Option<WorktreeId> },

    // Git operations
    #[serde(rename = "git.status")]
    GitStatus { worktree_id: WorktreeId },
    #[serde(rename = "git.diff")]
    GitDiff { worktree_id: WorktreeId, staged: bool },
    #[serde(rename = "git.commit")]
    GitCommit { worktree_id: WorktreeId, message: String, amend: bool },
    #[serde(rename = "git.push")]
    GitPush { worktree_id: WorktreeId, remote: String, branch: String },
    #[serde(rename = "git.branch")]
    GitBranch { worktree_id: WorktreeId, create: Option<String>, delete: Option<String> },
    #[serde(rename = "git.log")]
    GitLog { worktree_id: WorktreeId, limit: usize },

    // SSH operations
    #[serde(rename = "ssh.connect")]
    SshConnect { host: String, user: String, port: u16, key_path: Option<String> },
    #[serde(rename = "ssh.exec")]
    SshExec { connection_id: String, command: String },
    #[serde(rename = "ssh.shell")]
    SshShell { connection_id: String },
    #[serde(rename = "ssh.tunnel")]
    SshTunnel { connection_id: String, local_port: u16, remote_host: String, remote_port: u16 },
    #[serde(rename = "ssh.disconnect")]
    SshDisconnect { connection_id: String },

    // System operations
    #[serde(rename = "system.status")]
    SystemStatus,
    #[serde(rename = "system.config")]
    SystemConfig,
    #[serde(rename = "system.shutdown")]
    SystemShutdown,
    #[serde(rename = "system.health")]
    SystemHealth,
}

/// Terminal size for IPC
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalSize {
    pub rows: u16,
    pub cols: u16,
}

/// Main response enum
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum Response {
    #[serde(rename = "ok")]
    Ok { data: serde_json::Value },
    #[serde(rename = "error")]
    Error { code: String, message: String },
    #[serde(rename = "stream")]
    Stream { data: serde_json::Value },
}

/// Protocol error codes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProtocolError {
    InvalidRequest,
    MethodNotFound,
    InternalError,
    NotFound,
    Unauthorized,
    Timeout,
    ConnectionClosed,
}

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for ProtocolError {}

/// Request ID for tracking
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RequestId(pub u64);

/// Envelope for request/response with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope<T> {
    pub id: RequestId,
    pub payload: T,
    pub metadata: HashMap<String, String>,
}

impl<T> Envelope<T> {
    pub fn new(id: RequestId, payload: T) -> Self {
        Self {
            id,
            payload,
            metadata: HashMap::new(),
        }
    }
}

/// Method metadata for introspection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodInfo {
    pub name: String,
    pub namespace: String,
    pub description: String,
    pub request_type: String,
    pub response_type: String,
}

impl Request {
    /// Get the method name
    pub fn method_name(&self) -> &'static str {
        match self {
            Request::WorktreeCreate { .. } => "worktree.create",
            Request::WorktreeList { .. } => "worktree.list",
            Request::WorktreeGet { .. } => "worktree.get",
            Request::WorktreeDelete { .. } => "worktree.delete",
            Request::WorktreeSwitch { .. } => "worktree.switch",
            Request::WorktreeStatus { .. } => "worktree.status",
            Request::WorktreePrune { .. } => "worktree.prune",
            Request::TerminalCreate { .. } => "terminal.create",
            Request::TerminalResize { .. } => "terminal.resize",
            Request::TerminalWrite { .. } => "terminal.write",
            Request::TerminalRead { .. } => "terminal.read",
            Request::TerminalKill { .. } => "terminal.kill",
            Request::TerminalList { .. } => "terminal.list",
            Request::AgentLaunch { .. } => "agent.launch",
            Request::AgentList { .. } => "agent.list",
            Request::AgentStop { .. } => "agent.stop",
            Request::AgentStatus { .. } => "agent.status",
            Request::AgentAccounts { .. } => "agent.accounts",
            Request::SessionCreate { .. } => "session.create",
            Request::SessionAttach { .. } => "session.attach",
            Request::SessionDetach { .. } => "session.detach",
            Request::SessionLogs { .. } => "session.logs",
            Request::SessionList { .. } => "session.list",
            Request::GitStatus { .. } => "git.status",
            Request::GitDiff { .. } => "git.diff",
            Request::GitCommit { .. } => "git.commit",
            Request::GitPush { .. } => "git.push",
            Request::GitBranch { .. } => "git.branch",
            Request::GitLog { .. } => "git.log",
            Request::SshConnect { .. } => "ssh.connect",
            Request::SshExec { .. } => "ssh.exec",
            Request::SshShell { .. } => "ssh.shell",
            Request::SshTunnel { .. } => "ssh.tunnel",
            Request::SshDisconnect { .. } => "ssh.disconnect",
            Request::SystemStatus { .. } => "system.status",
            Request::SystemConfig { .. } => "system.config",
            Request::SystemShutdown { .. } => "system.shutdown",
            Request::SystemHealth { .. } => "system.health",
        }
    }

    /// Get the namespace
    pub fn namespace(&self) -> &'static str {
        self.method_name().split('.').next().unwrap_or("")
    }
}

/// All available methods for introspection
pub fn all_methods() -> Vec<MethodInfo> {
    vec![
        MethodInfo { name: "create".to_string(), namespace: "worktree".to_string(), description: "Create a new worktree".to_string(), request_type: "WorktreeCreate".to_string(), response_type: "WorktreeId".to_string() },
        MethodInfo { name: "list".to_string(), namespace: "worktree".to_string(), description: "List worktrees".to_string(), request_type: "WorktreeList".to_string(), response_type: "Vec<Worktree>".to_string() },
        MethodInfo { name: "get".to_string(), namespace: "worktree".to_string(), description: "Get worktree details".to_string(), request_type: "WorktreeGet".to_string(), response_type: "Worktree".to_string() },
        MethodInfo { name: "delete".to_string(), namespace: "worktree".to_string(), description: "Delete a worktree".to_string(), request_type: "WorktreeDelete".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "switch".to_string(), namespace: "worktree".to_string(), description: "Switch worktree branch".to_string(), request_type: "WorktreeSwitch".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "status".to_string(), namespace: "worktree".to_string(), description: "Get worktree status".to_string(), request_type: "WorktreeStatus".to_string(), response_type: "WorktreeStatus".to_string() },
        MethodInfo { name: "prune".to_string(), namespace: "worktree".to_string(), description: "Prune stale worktrees".to_string(), request_type: "WorktreePrune".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "create".to_string(), namespace: "terminal".to_string(), description: "Create a new terminal".to_string(), request_type: "TerminalCreate".to_string(), response_type: "TerminalId".to_string() },
        MethodInfo { name: "resize".to_string(), namespace: "terminal".to_string(), description: "Resize terminal".to_string(), request_type: "TerminalResize".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "write".to_string(), namespace: "terminal".to_string(), description: "Write to terminal".to_string(), request_type: "TerminalWrite".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "read".to_string(), namespace: "terminal".to_string(), description: "Read from terminal".to_string(), request_type: "TerminalRead".to_string(), response_type: "Vec<u8>".to_string() },
        MethodInfo { name: "kill".to_string(), namespace: "terminal".to_string(), description: "Kill terminal".to_string(), request_type: "TerminalKill".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "list".to_string(), namespace: "terminal".to_string(), description: "List terminals".to_string(), request_type: "TerminalList".to_string(), response_type: "Vec<Terminal>".to_string() },
        MethodInfo { name: "launch".to_string(), namespace: "agent".to_string(), description: "Launch an agent".to_string(), request_type: "AgentLaunch".to_string(), response_type: "SessionId".to_string() },
        MethodInfo { name: "list".to_string(), namespace: "agent".to_string(), description: "List available agents".to_string(), request_type: "AgentList".to_string(), response_type: "Vec<AgentInfo>".to_string() },
        MethodInfo { name: "stop".to_string(), namespace: "agent".to_string(), description: "Stop an agent".to_string(), request_type: "AgentStop".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "status".to_string(), namespace: "agent".to_string(), description: "Get agent status".to_string(), request_type: "AgentStatus".to_string(), response_type: "AgentStatus".to_string() },
        MethodInfo { name: "accounts".to_string(), namespace: "agent".to_string(), description: "List agent accounts".to_string(), request_type: "AgentAccounts".to_string(), response_type: "Vec<AccountInfo>".to_string() },
        MethodInfo { name: "create".to_string(), namespace: "session".to_string(), description: "Create a session".to_string(), request_type: "SessionCreate".to_string(), response_type: "SessionId".to_string() },
        MethodInfo { name: "attach".to_string(), namespace: "session".to_string(), description: "Attach to session".to_string(), request_type: "SessionAttach".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "detach".to_string(), namespace: "session".to_string(), description: "Detach from session".to_string(), request_type: "SessionDetach".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "logs".to_string(), namespace: "session".to_string(), description: "Get session logs".to_string(), request_type: "SessionLogs".to_string(), response_type: "Vec<String>".to_string() },
        MethodInfo { name: "list".to_string(), namespace: "session".to_string(), description: "List sessions".to_string(), request_type: "SessionList".to_string(), response_type: "Vec<Session>".to_string() },
        MethodInfo { name: "status".to_string(), namespace: "git".to_string(), description: "Get git status".to_string(), request_type: "GitStatus".to_string(), response_type: "GitStatus".to_string() },
        MethodInfo { name: "diff".to_string(), namespace: "git".to_string(), description: "Get git diff".to_string(), request_type: "GitDiff".to_string(), response_type: "String".to_string() },
        MethodInfo { name: "commit".to_string(), namespace: "git".to_string(), description: "Create commit".to_string(), request_type: "GitCommit".to_string(), response_type: "String".to_string() },
        MethodInfo { name: "push".to_string(), namespace: "git".to_string(), description: "Push to remote".to_string(), request_type: "GitPush".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "branch".to_string(), namespace: "git".to_string(), description: "Manage branches".to_string(), request_type: "GitBranch".to_string(), response_type: "Vec<String>".to_string() },
        MethodInfo { name: "log".to_string(), namespace: "git".to_string(), description: "Get git log".to_string(), request_type: "GitLog".to_string(), response_type: "Vec<CommitInfo>".to_string() },
        MethodInfo { name: "connect".to_string(), namespace: "ssh".to_string(), description: "Connect via SSH".to_string(), request_type: "SshConnect".to_string(), response_type: "ConnectionId".to_string() },
        MethodInfo { name: "exec".to_string(), namespace: "ssh".to_string(), description: "Execute command via SSH".to_string(), request_type: "SshExec".to_string(), response_type: "String".to_string() },
        MethodInfo { name: "shell".to_string(), namespace: "ssh".to_string(), description: "Open SSH shell".to_string(), request_type: "SshShell".to_string(), response_type: "TerminalId".to_string() },
        MethodInfo { name: "tunnel".to_string(), namespace: "ssh".to_string(), description: "Create SSH tunnel".to_string(), request_type: "SshTunnel".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "disconnect".to_string(), namespace: "ssh".to_string(), description: "Disconnect SSH".to_string(), request_type: "SshDisconnect".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "status".to_string(), namespace: "system".to_string(), description: "Get system status".to_string(), request_type: "SystemStatus".to_string(), response_type: "SystemStatus".to_string() },
        MethodInfo { name: "config".to_string(), namespace: "system".to_string(), description: "Get system config".to_string(), request_type: "SystemConfig".to_string(), response_type: "Config".to_string() },
        MethodInfo { name: "shutdown".to_string(), namespace: "system".to_string(), description: "Shutdown system".to_string(), request_type: "SystemShutdown".to_string(), response_type: "()".to_string() },
        MethodInfo { name: "health".to_string(), namespace: "system".to_string(), description: "Health check".to_string(), request_type: "SystemHealth".to_string(), response_type: "HealthStatus".to_string() },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_serialization() {
        let req = Request::WorktreeCreate {
            branch: "feature/test".to_string(),
            base: Some("main".to_string()),
            repo_id: RepositoryId::new(),
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("worktree.create"));
    }

    #[test]
    fn test_response_serialization() {
        let resp = Response::Ok { data: serde_json::json!({"id": "123"}) };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("ok"));
    }

    #[test]
    fn test_method_names() {
        assert_eq!(Request::SystemHealth.method_name(), "system.health");
        assert_eq!(Request::SystemHealth.namespace(), "system");
    }
}