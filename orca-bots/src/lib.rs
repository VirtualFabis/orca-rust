//! # orca-bots
//!
//! Bot platform for orca-rust

pub mod runner;
pub mod triggers;
pub mod memory;

pub use runner::BotRunner;
pub use triggers::Trigger;
pub use memory::BotMemory;