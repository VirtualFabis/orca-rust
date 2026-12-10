//! Host API for plugins

use orca_core::Result;

/// Host API exposed to plugins
pub struct HostApi {
    // TODO: Add host functions
}

impl HostApi {
    pub fn new() -> Self {
        Self {}
    }

    pub fn register_ui(&self, plugin_id: &str, component: &str) -> Result<()> {
        // TODO: Register UI component
        Ok(())
    }

    pub fn register_command(&self, plugin_id: &str, command: &str) -> Result<()> {
        // TODO: Register command
        Ok(())
    }
}

impl Default for HostApi {
    fn default() -> Self {
        Self::new()
    }
}