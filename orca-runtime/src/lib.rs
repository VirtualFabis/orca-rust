//! # orca-runtime
//!
//! Daemon runtime for orca-rust

pub mod daemon;
pub mod ipc_server;
pub mod worktree_manager;
pub mod session_manager;
pub mod agent_manager;
pub mod terminal_manager;
pub mod ssh_pool;
pub mod config;

pub use daemon::{Daemon, Shutdown, BootstrapMetadata, HealthStatus};
pub use config::RuntimeConfig;
pub use worktree_manager::WorktreeManager;
pub use session_manager::SessionManager;
pub use terminal_manager::TerminalManager;
pub use agent_manager::AgentManager;
pub use ssh_pool::SshConnectionPool;