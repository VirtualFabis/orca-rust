//! Push gateway

use orca_core::Result;

/// Push gateway for mobile notifications
pub struct PushGateway {
    // TODO: Add push gateway state
}

impl PushGateway {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn send(&self, device_token: &str, title: &str, body: &str) -> Result<()> {
        // TODO: Send push notification
        Ok(())
    }
}

impl Default for PushGateway {
    fn default() -> Self {
        Self::new()
    }
}