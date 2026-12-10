//! Plugin runtime

use orca_core::Result;

/// Plugin runtime using wasmtime
pub struct PluginRuntime {
    // TODO: Add wasmtime engine
}

impl PluginRuntime {
    pub fn new() -> Result<Self> {
        Ok(Self {})
    }

    pub async fn load(&self, wasm_path: &str) -> Result<()> {
        // TODO: Load WASM plugin
        Ok(())
    }

    pub async fn call(&self, plugin_id: &str, function: &str, args: &[u8]) -> Result<Vec<u8>> {
        // TODO: Call plugin function
        Ok(vec![])
    }
}

impl Default for PluginRuntime {
    fn default() -> Self {
        Self::new().unwrap()
    }
}