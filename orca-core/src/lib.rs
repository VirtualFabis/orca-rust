//! # orca-core
//!
//! Core domain types, traits, and errors for the orca-rust workspace.
//!
//! This crate provides the fundamental building blocks used across all other crates:
//! - Error types with `thiserror`
//! - Result type alias
//! - ID generation using ULID
//! - Core domain traits: `Worktree`, `Session`, `Terminal`, `Agent`, `Repository`
//! - Configuration loading

pub mod error;
pub mod id;
pub mod traits;
pub mod config;

pub use error::{Error, Result};
pub use id::{Id, WorktreeId, SessionId, TerminalId, AgentId, RepositoryId};
pub use traits::{Worktree, Session, Terminal, Agent, Repository};
pub use config::Config;