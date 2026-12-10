//! Mobile transport

use orca_core::Result;

/// Mobile transport
pub struct MobileTransport {
    // TODO: Add transport state
}

impl MobileTransport {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn connect(&self) -> Result<()> {
        // TODO: Connect to relay
        Ok(())
    }

    pub async fn send(&self, data: &[u8]) -> Result<()> {
        // TODO: Send data
        Ok(())
    }
}

impl Default for MobileTransport {
    fn default() -> Self {
        Self::new()
    }
}