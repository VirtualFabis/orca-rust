//! Runtime configuration

use orca_core::Config;

/// Runtime-specific configuration
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub core: Config,
    pub socket_path: Option<String>,
    pub named_pipe_name: Option<String>,
    pub websocket_port: u16,
}

impl RuntimeConfig {
    pub fn from_core(core: Config) -> Self {
        Self {
            websocket_port: core.daemon.websocket_port,
            socket_path: core.daemon.socket_path,
            named_pipe_name: core.daemon.named_pipe_name,
            core,
        }
    }
}