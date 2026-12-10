//! Bot memory

use orca_core::Result;
use std::path::PathBuf;

/// Bot memory (SOUL.md, MEMORY.md)
pub struct BotMemory {
    workspace: PathBuf,
}

impl BotMemory {
    pub fn new(workspace: PathBuf) -> Self {
        Self { workspace }
    }

    pub fn read_soul(&self) -> Result<String> {
        let path = self.workspace.join("SOUL.md");
        Ok(std::fs::read_to_string(path).unwrap_or_default())
    }

    pub fn read_memory(&self) -> Result<String> {
        let path = self.workspace.join("MEMORY.md");
        Ok(std::fs::read_to_string(path).unwrap_or_default())
    }

    pub fn write_memory(&self, content: &str) -> Result<()> {
        let path = self.workspace.join("MEMORY.md");
        std::fs::write(path, content)?;
        Ok(())
    }
}