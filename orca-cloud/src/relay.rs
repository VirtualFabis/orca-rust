//! Cloud relay server

use orca_core::Result;

/// Relay server
pub struct RelayServer {
    // TODO: Add relay state
}

impl RelayServer {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn start(&self) -> Result<()> {
        // TODO: Start relay server
        Ok(())
    }
}

impl Default for RelayServer {
    fn default() -> Self {
        Self::new()
    }
}