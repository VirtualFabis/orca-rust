//! Configuration loading for orca-rust

use crate::{Error, Result};
use config::{Config as ConfigBuilder, File, FileFormat, Environment, ConfigError};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub daemon: DaemonConfig,
    pub ui: UiConfig,
    pub terminal: TerminalConfig,
    pub agents: AgentsConfig,
    pub git: GitConfig,
    pub ssh: SshConfig,
    pub plugins: PluginsConfig,
}

/// Daemon configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonConfig {
    pub socket_path: Option<String>,
    pub named_pipe_name: Option<String>,
    pub websocket_port: u16,
    pub log_level: String,
}

/// UI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub theme: String,
    pub font_family: String,
    pub font_size: f32,
    pub show_line_numbers: bool,
}

/// Terminal configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    pub shell: String,
    pub shell_args: Vec<String>,
    pub scrollback_lines: usize,
    pub cursor_blink: bool,
}

/// Agents configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentsConfig {
    pub default_agent: String,
    pub agents: std::collections::HashMap<String, AgentConfig>,
}

/// Individual agent configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub command: String,
    pub args: Vec<String>,
    pub env: std::collections::HashMap<String, String>,
    pub working_dir: Option<String>,
}

/// Git configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitConfig {
    pub user_name: Option<String>,
    pub user_email: Option<String>,
    pub default_branch: String,
    pub auto_fetch: bool,
}

/// SSH configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConfig {
    pub known_hosts_path: Option<String>,
    pub default_key_path: Option<String>,
    pub connection_timeout: u64,
}

/// Plugins configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginsConfig {
    pub enabled: bool,
    pub plugin_dir: Option<String>,
    pub allowed_capabilities: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            daemon: DaemonConfig {
                socket_path: Some("/tmp/orca.sock".to_string()),
                named_pipe_name: Some(r"\\.\pipe\orca".to_string()),
                websocket_port: 6768,
                log_level: "info".to_string(),
            },
            ui: UiConfig {
                theme: "dark".to_string(),
                font_family: "JetBrains Mono".to_string(),
                font_size: 14.0,
                show_line_numbers: true,
            },
            terminal: TerminalConfig {
                shell: if cfg!(windows) { "powershell.exe".to_string() } else { "bash".to_string() },
                shell_args: vec![],
                scrollback_lines: 10000,
                cursor_blink: true,
            },
            agents: AgentsConfig {
                default_agent: "claude".to_string(),
                agents: std::collections::HashMap::new(),
            },
            git: GitConfig {
                user_name: None,
                user_email: None,
                default_branch: "main".to_string(),
                auto_fetch: true,
            },
            ssh: SshConfig {
                known_hosts_path: None,
                default_key_path: None,
                connection_timeout: 30,
            },
            plugins: PluginsConfig {
                enabled: false,
                plugin_dir: None,
                allowed_capabilities: vec![],
            },
        }
    }
}

impl Config {
    /// Load configuration from layered sources:
    /// 1. Default values
    /// 2. User config: ~/.config/orca/config.toml
    /// 3. Repo config: orca.yaml (in repo root)
    /// 4. Environment variables: ORCA_*
    pub fn load() -> Result<Self> {
        let mut builder = ConfigBuilder::builder();

        // 1. Defaults
        builder = builder.set_override("daemon.websocket_port", 6768)?;

        // 2. User config
        if let Some(user_config) = Self::user_config_path() {
            if user_config.exists() {
                builder = builder.add_source(File::from(user_config.clone()).format(FileFormat::Toml));
            }
        }

        // 3. Repo config (orca.yaml)
        if let Some(repo_config) = Self::repo_config_path() {
            if repo_config.exists() {
                builder = builder.add_source(File::from(repo_config.clone()).format(FileFormat::Yaml));
            }
        }

        // 4. Environment variables
        builder = builder.add_source(Environment::with_prefix("ORCA").separator("__"));

        let config: Config = builder.build()?.try_deserialize()?;
        Ok(config)
    }

    fn user_config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("orca").join("config.toml"))
    }

    fn repo_config_path() -> Option<PathBuf> {
        std::env::current_dir().ok().map(|p| p.join("orca.yaml"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.daemon.websocket_port, 6768);
        assert_eq!(config.ui.theme, "dark");
    }
}