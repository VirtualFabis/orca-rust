//! SSH session

use orca_core::{Result, TerminalId, TerminalSize};
use async_trait::async_trait;

/// SSH session
pub struct SshSession {
    // TODO: Add session state
}

impl SshSession {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn exec(&self, command: &str) -> Result<String> {
        // TODO: Implement command execution
        Ok(String::new())
    }

    pub async fn shell(&self) -> Result<TerminalId> {
        // TODO: Implement shell
        Ok(TerminalId::new())
    }

    pub async fn tunnel(&self, local_port: u16, remote_host: &str, remote_port: u16) -> Result<()> {
        // TODO: Implement tunneling
        Ok(())
    }
}

impl Default for SshSession {
    fn default() -> Self {
        Self::new()
    }
}