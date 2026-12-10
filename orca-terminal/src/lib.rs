//! # orca-terminal
//!
//! PTY and terminal management using portable-pty for orca-rust

pub mod pty;
pub mod buffer;
pub mod renderer;

pub use pty::{PtyManager, PtyHandle};
pub use buffer::TerminalBuffer;
pub use renderer::TerminalRenderer;