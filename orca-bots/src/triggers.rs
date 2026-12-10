//! Bot triggers

use orca_core::Result;
use serde::{Deserialize, Serialize};

/// Trigger types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Trigger {
    Slack { channel: String, event: String },
    Linear { webhook: String },
    GitHub { event: String, repo: String },
    Cron { expression: String },
    Webhook { path: String },
}

impl Trigger {
    pub fn matches(&self, event: &str) -> bool {
        // TODO: Implement trigger matching
        true
    }
}