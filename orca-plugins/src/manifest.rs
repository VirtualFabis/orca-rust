//! Plugin manifest

use orca_core::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Plugin manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub capabilities: Vec<String>,
    pub entry_point: String,
    pub config: HashMap<String, serde_json::Value>,
}

impl PluginManifest {
    pub fn from_file(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let manifest: PluginManifest = toml::from_str(&content)?;
        Ok(manifest)
    }
}