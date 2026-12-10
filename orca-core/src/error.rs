//! Error types for orca-core

use thiserror::Error;
use config::ConfigError;

/// Main error type for the orca workspace
#[derive(Error, Debug)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Transport error: {message}")]
    Transport { message: String },

    #[error("Protocol error: {message}")]
    Protocol { message: String },

    #[error("Not found: {resource}")]
    NotFound { resource: String },

    #[error("Invalid input: {message}")]
    InvalidInput { message: String },

    #[error("Internal error: {message}")]
    Internal { message: String },

    #[error("Git error: {message}")]
    Git { message: String },

    #[error("SSH error: {message}")]
    Ssh { message: String },

    #[error("SQL error: {0}")]
    Sql(#[from] sqlx::Error),

    #[error("IPC error: {message}")]
    Ipc { message: String },

    #[error("Terminal error: {message}")]
    Terminal { message: String },

    #[error("Browser error: {message}")]
    Browser { message: String },

    #[error("Plugin error: {message}")]
    Plugin { message: String },

    #[error("Agent error: {message}")]
    Agent { message: String },
}

/// Convenience result type
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn transport(message: impl Into<String>) -> Self {
        Self::Transport { message: message.into() }
    }

    pub fn protocol(message: impl Into<String>) -> Self {
        Self::Protocol { message: message.into() }
    }

    pub fn config(message: impl Into<String>) -> Self {
        Self::Config(config::ConfigError::Message(message.into()))
    }

    pub fn not_found(resource: impl Into<String>) -> Self {
        Self::NotFound { resource: resource.into() }
    }

    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::InvalidInput { message: message.into() }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal { message: message.into() }
    }

    pub fn ipc(message: impl Into<String>) -> Self {
        Self::Ipc { message: message.into() }
    }

    pub fn terminal(message: impl Into<String>) -> Self {
        Self::Terminal { message: message.into() }
    }

    pub fn browser(message: impl Into<String>) -> Self {
        Self::Browser { message: message.into() }
    }

    pub fn plugin(message: impl Into<String>) -> Self {
        Self::Plugin { message: message.into() }
    }

    pub fn agent(message: impl Into<String>) -> Self {
        Self::Agent { message: message.into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_construction() {
        let err = Error::transport("connection failed");
        assert!(err.to_string().contains("Transport error"));
    }

    #[test]
    fn test_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: Error = io_err.into();
        assert!(matches!(err, Error::Io(_)));
    }
}