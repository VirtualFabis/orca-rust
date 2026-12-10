//! SSH client

use crate::Error;
use orca_core::{Result, AgentId};
use async_trait::async_trait;
use russh::client::{Config, Handle};
use russh::keys::key::PrivateKeyWithHashAlg;
use std::path::PathBuf;
use std::sync::Arc;

/// SSH client wrapper
pub struct SshClient {
    config: Arc<Config>,
    handle: Option<Handle<ClientHandler>>,
}

struct ClientHandler;

impl russh::client::Handler for ClientHandler {
    type Error = russh::Error;
}

impl SshClient {
    pub fn new() -> Self {
        let config = Config::default();
        Self { config: Arc::new(config), handle: None }
    }

    pub async fn connect(&mut self, host: &str, port: u16, user: &str, key_path: Option<&PathBuf>) -> Result<()> {
        // TODO: Implement SSH connection
        Ok(())
    }
}

impl Default for SshClient {
    fn default() -> Self {
        Self::new()
    }
}