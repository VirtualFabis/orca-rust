//! # orca-cli
//!
//! CLI binary for orca-rust

use clap::{Parser, Subcommand};
use orca_core::Result;
use orca_ipc::{Request, Response, protocol::MethodInfo};
use orca_ipc::transport::{create_transport, Transport};
use orca_ipc::serialization::{Codec, BincodeCodec, FramedCodec};
use std::path::PathBuf;
use dirs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::{info, debug};

#[derive(Parser)]
#[command(name = "orca", version, about = "Orca - AI Orchestrator")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    /// Daemon socket path (auto-detected if not specified)
    #[arg(long, global = true)]
    socket: Option<String>,
    
    /// Daemon named pipe name (Windows)
    #[arg(long, global = true)]
    pipe: Option<String>,
    
    /// WebSocket URL
    #[arg(long, global = true)]
    ws: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Worktree commands
    Worktree {
        #[command(subcommand)]
        command: WorktreeCommands,
    },
    /// Terminal commands
    Terminal {
        #[command(subcommand)]
        command: TerminalCommands,
    },
    /// Agent commands
    Agent {
        #[command(subcommand)]
        command: AgentCommands,
    },
    /// Session commands
    Session {
        #[command(subcommand)]
        command: SessionCommands,
    },
    /// Git commands
    Git {
        #[command(subcommand)]
        command: GitCommands,
    },
    /// SSH commands
    Ssh {
        #[command(subcommand)]
        command: SshCommands,
    },
    /// System commands
    System {
        #[command(subcommand)]
        command: SystemCommands,
    },
    /// Start daemon
    Serve,
    /// Show status
    Status,
}

#[derive(Subcommand)]
enum WorktreeCommands {
    Create { branch: String, base: Option<String> },
    List,
    Get { id: String },
    Delete { id: String, force: bool },
    Switch { id: String, branch: String },
    Status { id: String },
    Prune,
}

#[derive(Subcommand)]
enum TerminalCommands {
    Create { session_id: String },
    Resize { id: String, rows: u16, cols: u16 },
    Write { id: String, data: String },
    Read { id: String },
    Kill { id: String },
    List,
}

#[derive(Subcommand)]
enum AgentCommands {
    Launch { agent: String, worktree: String },
    List,
    Stop { session_id: String },
    Status { session_id: String },
    Accounts { agent: String },
}

#[derive(Subcommand)]
enum SessionCommands {
    Create { worktree: String, agent: String },
    Attach { id: String },
    Detach { id: String },
    Logs { id: String, follow: bool },
    List,
}

#[derive(Subcommand)]
enum GitCommands {
    Status { worktree: String },
    Diff { worktree: String, staged: bool },
    Commit { worktree: String, message: String, amend: bool },
    Push { worktree: String, remote: String, branch: String },
    Branch { worktree: String, create: Option<String>, delete: Option<String> },
    Log { worktree: String, limit: usize },
}

#[derive(Subcommand)]
enum SshCommands {
    Connect { host: String, user: String, port: u16, key: Option<String> },
    Exec { connection: String, command: String },
    Shell { connection: String },
    Tunnel { connection: String, local: u16, remote_host: String, remote_port: u16 },
    Disconnect { connection: String },
}

#[derive(Subcommand)]
enum SystemCommands {
    Status,
    Config,
    Shutdown,
    Health,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    match cli.command {
        Commands::Worktree { command } => handle_worktree(command, &cli).await,
        Commands::Terminal { command } => handle_terminal(command, &cli).await,
        Commands::Agent { command } => handle_agent(command, &cli).await,
        Commands::Session { command } => handle_session(command, &cli).await,
        Commands::Git { command } => handle_git(command, &cli).await,
        Commands::Ssh { command } => handle_ssh(command, &cli).await,
        Commands::System { command } => handle_system(command, &cli).await,
        Commands::Serve => handle_serve().await,
        Commands::Status => handle_status(&cli).await,
    }
}

async fn handle_worktree(cmd: WorktreeCommands, cli: &Cli) -> Result<()> {
    let request = match cmd {
        WorktreeCommands::Create { branch, base } => Request::WorktreeCreate { 
            branch, base, 
            repo_id: orca_core::RepositoryId::new() // Would need to resolve
        },
        WorktreeCommands::List => Request::WorktreeList { repo_id: None },
        WorktreeCommands::Get { id } => Request::WorktreeGet { id: orca_core::WorktreeId::from_string(&id) },
        WorktreeCommands::Delete { id, force } => Request::WorktreeDelete { id: orca_core::WorktreeId::from_string(&id), force },
        WorktreeCommands::Switch { id, branch } => Request::WorktreeSwitch { id: orca_core::WorktreeId::from_string(&id), branch },
        WorktreeCommands::Status { id } => Request::WorktreeStatus { id: orca_core::WorktreeId::from_string(&id) },
        WorktreeCommands::Prune => Request::WorktreePrune { repo_id: orca_core::RepositoryId::new() },
    };
    
    let response = send_request(request, cli).await?;
    print_response(response);
    Ok(())
}

async fn handle_terminal(cmd: TerminalCommands, cli: &Cli) -> Result<()> {
    let request = match cmd {
        TerminalCommands::Create { session_id } => Request::TerminalCreate { 
            session_id: orca_core::SessionId::from_string(&session_id), 
            size: orca_ipc::protocol::TerminalSize { rows: 24, cols: 80 }
        },
        TerminalCommands::Resize { id, rows, cols } => Request::TerminalResize { 
            id: orca_core::TerminalId::from_string(&id), 
            size: orca_ipc::protocol::TerminalSize { rows, cols }
        },
        TerminalCommands::Write { id, data } => Request::TerminalWrite { 
            id: orca_core::TerminalId::from_string(&id), 
            data: data.into_bytes()
        },
        TerminalCommands::Read { id } => Request::TerminalRead { id: orca_core::TerminalId::from_string(&id) },
        TerminalCommands::Kill { id } => Request::TerminalKill { id: orca_core::TerminalId::from_string(&id) },
        TerminalCommands::List => Request::TerminalList { session_id: None },
    };
    
    let response = send_request(request, cli).await?;
    print_response(response);
    Ok(())
}

async fn handle_agent(cmd: AgentCommands, cli: &Cli) -> Result<()> {
    let request = match cmd {
        AgentCommands::Launch { agent, worktree } => Request::AgentLaunch { 
            agent_name: agent, 
            worktree_id: orca_core::WorktreeId::from_string(&worktree), 
            args: vec![]
        },
        AgentCommands::List => Request::AgentList,
        AgentCommands::Stop { session_id } => Request::AgentStop { session_id: orca_core::SessionId::from_string(&session_id) },
        AgentCommands::Status { session_id } => Request::AgentStatus { session_id: orca_core::SessionId::from_string(&session_id) },
        AgentCommands::Accounts { agent } => Request::AgentAccounts { agent_name: agent },
    };
    
    let response = send_request(request, cli).await?;
    print_response(response);
    Ok(())
}

async fn handle_session(cmd: SessionCommands, cli: &Cli) -> Result<()> {
    let request = match cmd {
        SessionCommands::Create { worktree, agent } => Request::SessionCreate { 
            worktree_id: orca_core::WorktreeId::from_string(&worktree), 
            agent_id: orca_core::AgentId::from_string(&agent)
        },
        SessionCommands::Attach { id } => Request::SessionAttach { id: orca_core::SessionId::from_string(&id) },
        SessionCommands::Detach { id } => Request::SessionDetach { id: orca_core::SessionId::from_string(&id) },
        SessionCommands::Logs { id, follow } => Request::SessionLogs { id: orca_core::SessionId::from_string(&id), follow },
        SessionCommands::List => Request::SessionList { worktree_id: None },
    };
    
    let response = send_request(request, cli).await?;
    print_response(response);
    Ok(())
}

async fn handle_git(cmd: GitCommands, cli: &Cli) -> Result<()> {
    let request = match cmd {
        GitCommands::Status { worktree } => Request::GitStatus { worktree_id: orca_core::WorktreeId::from_string(&worktree) },
        GitCommands::Diff { worktree, staged } => Request::GitDiff { worktree_id: orca_core::WorktreeId::from_string(&worktree), staged },
        GitCommands::Commit { worktree, message, amend } => Request::GitCommit { worktree_id: orca_core::WorktreeId::from_string(&worktree), message, amend },
        GitCommands::Push { worktree, remote, branch } => Request::GitPush { worktree_id: orca_core::WorktreeId::from_string(&worktree), remote, branch },
        GitCommands::Branch { worktree, create, delete } => Request::GitBranch { worktree_id: orca_core::WorktreeId::from_string(&worktree), create, delete },
        GitCommands::Log { worktree, limit } => Request::GitLog { worktree_id: orca_core::WorktreeId::from_string(&worktree), limit },
    };
    
    let response = send_request(request, cli).await?;
    print_response(response);
    Ok(())
}

async fn handle_ssh(cmd: SshCommands, cli: &Cli) -> Result<()> {
    let request = match cmd {
        SshCommands::Connect { host, user, port, key } => Request::SshConnect { host, user, port, key_path: key },
        SshCommands::Exec { connection, command } => Request::SshExec { connection_id: connection, command },
        SshCommands::Shell { connection } => Request::SshShell { connection_id: connection },
        SshCommands::Tunnel { connection, local, remote_host, remote_port } => Request::SshTunnel { connection_id: connection, local_port: local, remote_host, remote_port },
        SshCommands::Disconnect { connection } => Request::SshDisconnect { connection_id: connection },
    };
    
    let response = send_request(request, cli).await?;
    print_response(response);
    Ok(())
}

async fn handle_system(cmd: SystemCommands, cli: &Cli) -> Result<()> {
    let request = match cmd {
        SystemCommands::Status => Request::SystemStatus,
        SystemCommands::Config => Request::SystemConfig,
        SystemCommands::Shutdown => Request::SystemShutdown,
        SystemCommands::Health => Request::SystemHealth,
    };
    
    let response = send_request(request, cli).await?;
    print_response(response);
    Ok(())
}

async fn handle_serve() -> Result<()> {
    info!("Starting orca-runtime daemon...");
    // This would start the daemon in-process
    // For now, just print message
    println!("Daemon would start here. Use `cargo run --bin orca-runtime` to run the daemon binary.");
    Ok(())
}

async fn handle_status(cli: &Cli) -> Result<()> {
    let response = send_request(Request::SystemHealth, cli).await?;
    print_response(response);
    Ok(())
}

/// Send request to daemon via IPC
async fn send_request(request: Request, cli: &Cli) -> Result<Response> {
    let codec = BincodeCodec;
    let framed = FramedCodec::new(codec);
    let request_data = framed.encode_framed(&request)?;
    
    // Determine transport
    let transport = create_transport();
    
    // Try to connect to daemon
    let addr = get_daemon_address(cli).await?;
    let mut stream = transport.connect(&addr).await?;
    
    // Send request
    transport.send(&mut stream, &request_data).await?;
    
    // Receive response
    let response_data = transport.receive(&mut stream).await?;
    transport.close(stream).await?;
    
    // Decode response
    let response: Response = codec.decode(&response_data)?;
    Ok(response)
}

async fn get_daemon_address(cli: &Cli) -> Result<String> {
    // Try WebSocket first
    if let Some(ws) = &cli.ws {
        return Ok(ws.clone());
    }
    
    // Try named pipe (Windows)
    #[cfg(windows)]
    {
        if let Some(pipe) = &cli.pipe {
            return Ok(pipe.clone());
        }
        // Check bootstrap metadata
        if let Ok(metadata) = read_bootstrap_metadata().await {
            if let Some(pipe) = metadata.named_pipe {
                return Ok(pipe);
            }
        }
    }
    
    // Try Unix socket
    #[cfg(unix)]
    {
        if let Some(socket) = &cli.socket {
            return Ok(socket.clone());
        }
        if let Ok(metadata) = read_bootstrap_metadata().await {
            if let Some(socket) = metadata.unix_socket {
                return Ok(socket);
            }
        }
        // Default socket path
        return Ok("/tmp/orca.sock".to_string());
    }
    
    // Default to WebSocket
    Ok("ws://localhost:6768/ws".to_string())
}

async fn read_bootstrap_metadata() -> Result<orca_runtime::BootstrapMetadata> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
    let metadata_path = config_dir.join("orca").join("orca-runtime.json");
    
    if metadata_path.exists() {
        let content = tokio::fs::read_to_string(&metadata_path).await?;
        let metadata: orca_runtime::BootstrapMetadata = serde_json::from_str(&content)?;
        Ok(metadata)
    } else {
        Err(anyhow::anyhow!("No bootstrap metadata found").into())
    }
}

fn print_response(response: Response) {
    match response {
        Response::Ok { data } => {
            println!("{}", serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string()));
        }
        Response::Error { code, message } => {
            eprintln!("Error [{}]: {}", code, message);
            std::process::exit(1);
        }
        Response::Stream { data } => {
            println!("Stream: {}", serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parsing() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}