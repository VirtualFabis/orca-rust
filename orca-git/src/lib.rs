//! # orca-git
//!
//! Git operations using gix for orca-rust

pub mod repository;
pub mod worktree;

pub use repository::Repository;
pub use worktree::Worktree;