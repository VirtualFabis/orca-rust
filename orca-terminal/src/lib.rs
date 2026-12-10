//! # orca-terminal
//!
//! Terminal PTY management using portable-pty

pub mod buffer;
pub mod pty;
pub mod renderer;

pub use buffer::{TerminalBuffer, PtyHandle};
pub use pty::PtyManager;