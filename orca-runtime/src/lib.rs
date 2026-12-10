//! # orca-runtime
//!
//! Daemon runtime for orca-rust

pub mod daemon;
pub mod ipc_server;
pub mod worktree_manager;
pub mod session_manager;
pub mod agent_manager;
pub mod config;

pub use daemon::Daemon;
pub use config::RuntimeConfig;