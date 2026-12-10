//! Bot runner

use orca_core::Result;

/// Bot runner
pub struct BotRunner {
    // TODO: Add runner state
}

impl BotRunner {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn run(&self, trigger: &str) -> Result<()> {
        // TODO: Run bot on trigger
        Ok(())
    }
}

impl Default for BotRunner {
    fn default() -> Self {
        Self::new()
    }
}