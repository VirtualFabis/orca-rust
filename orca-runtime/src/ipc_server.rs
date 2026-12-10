//! IPC server

use orca_core::Result;

/// IPC server
pub struct IpcServer {
    // TODO: Add server state
}

impl IpcServer {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn start(&self) -> Result<()> {
        // TODO: Start IPC listeners
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        // TODO: Stop IPC listeners
        Ok(())
    }
}

impl Default for IpcServer {
    fn default() -> Self {
        Self::new()
    }
}