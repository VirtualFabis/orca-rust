//! # orca-git
//!
//! Git operations using gix (gitoxide)

pub mod repository;
pub mod worktree;

pub use repository::{Repository, RepositoryManager};
pub use worktree::{Worktree, WorktreeManager};