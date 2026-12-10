//! orca-runtime daemon binary

use orca_core::Config;
use orca_runtime::{Daemon, RuntimeConfig};
use tracing::{info, error};
use std::process;

#[tokio::main]
async fn main() {
    // Initialize tracing early
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!("Starting orca-runtime v{}", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let config = match Config::load() {
        Ok(c) => c,
        Err(e) => {
            error!("Failed to load configuration: {}", e);
            process::exit(1);
        }
    };

    let runtime_config = RuntimeConfig::from_core(config);

    // Create and run daemon
    let daemon = match Daemon::new(runtime_config) {
        Ok(d) => d,
        Err(e) => {
            error!("Failed to create daemon: {}", e);
            process::exit(1);
        }
    };

    if let Err(e) = daemon.run().await {
        error!("Daemon error: {}", e);
        process::exit(1);
    }

    info!("Daemon stopped gracefully");
}