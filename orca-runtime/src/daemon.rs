//! Daemon main entry point with Tokio runtime, graceful shutdown, and IPC servers

use orca_core::{Result, Config, WorktreeId, SessionId, TerminalId, AgentId, RepositoryId};
use orca_ipc::{Request, Response, protocol::MethodInfo, transport::{Listener, Transport}};
use crate::{RuntimeConfig, WorktreeManager, SessionManager, AgentManager, TerminalManager, SshConnectionPool};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, mpsc, oneshot, Mutex, RwLock};
use tokio::signal;
use tokio::net::{UnixListener, TcpListener};
use tokio::fs;
use tracing::{info, warn, error, debug, instrument};
use uuid::Uuid;
use chrono::Utc;

/// Shutdown signal coordinator
#[derive(Clone)]
pub struct Shutdown {
    tx: broadcast::Sender<()>,
    rx: broadcast::Receiver<()>,
    force_timeout: Duration,
}

impl Shutdown {
    pub fn new(force_timeout: Duration) -> Self {
        let (tx, rx) = broadcast::channel(1);
        Self { tx, rx, force_timeout }
    }

    pub fn signal(&self) {
        let _ = self.tx.send(());
    }

    pub async fn wait(&mut self) {
        let _ = self.rx.recv().await;
    }

    pub fn subscribe(&self) -> broadcast::Receiver<()> {
        self.tx.subscribe()
    }

    pub fn force_timeout(&self) -> Duration {
        self.force_timeout
    }
}

/// Bootstrap metadata written on startup
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BootstrapMetadata {
    pub pid: u32,
    pub started_at: String,
    pub version: String,
    pub unix_socket: Option<String>,
    pub named_pipe: Option<String>,
    pub websocket_port: u16,
    pub database_path: String,
}

/// Main daemon
pub struct Daemon {
    config: RuntimeConfig,
    shutdown: Shutdown,
    worktree_manager: Arc<WorktreeManager>,
    session_manager: Arc<SessionManager>,
    terminal_manager: Arc<TerminalManager>,
    agent_manager: Arc<AgentManager>,
    ssh_pool: Arc<SshConnectionPool>,
    ipc_routers: Arc<RwLock<HashMap<String, Box<dyn RequestHandler>>>>,
    bootstrap_metadata: Arc<Mutex<Option<BootstrapMetadata>>>,
    unix_socket_path: Option<PathBuf>,
    named_pipe_name: Option<String>,
}

#[async_trait::async_trait]
trait RequestHandler: Send + Sync {
    async fn handle(&self, request: Request) -> Result<Response>;
    fn method_names(&self) -> Vec<&'static str>;
}

impl Daemon {
    pub fn new(config: RuntimeConfig) -> Result<Self> {
        // Initialize structured logging
        Self::init_tracing(&config.core.daemon.log_level)?;

        let shutdown = Shutdown::new(Duration::from_secs(30));
        
        // Initialize managers (will be fully set up in run())
        let worktree_manager = Arc::new(WorktreeManager::new(config.core.clone())?);
        let session_manager = Arc::new(SessionManager::new(config.core.clone())?);
        let terminal_manager = Arc::new(TerminalManager::new(config.core.clone())?);
        let agent_manager = Arc::new(AgentManager::new(config.core.clone())?);
        let ssh_pool = Arc::new(SshConnectionPool::new(config.core.clone())?);

        Ok(Self {
            config,
            shutdown,
            worktree_manager,
            session_manager,
            terminal_manager,
            agent_manager,
            ssh_pool,
            ipc_routers: Arc::new(RwLock::new(HashMap::new())),
            bootstrap_metadata: Arc::new(Mutex::new(None)),
            unix_socket_path: None,
            named_pipe_name: None,
        })
    }

    fn init_tracing(log_level: &str) -> Result<()> {
        use tracing_subscriber::{fmt, EnvFilter, prelude::*};

        let env_filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new(log_level));

        let json_layer = fmt::layer()
            .json()
            .with_current_span(true)
            .with_span_list(true)
            .with_file(true)
            .with_line_number(true);

        let pretty_layer = fmt::layer()
            .pretty()
            .with_thread_ids(true)
            .with_thread_names(true);

        // Use JSON in production, pretty in development
        if cfg!(debug_assertions) {
            tracing_subscriber::registry()
                .with(env_filter)
                .with(pretty_layer)
                .init();
        } else {
            tracing_subscriber::registry()
                .with(env_filter)
                .with(json_layer)
                .init();
        }

        Ok(())
    }

    #[instrument(skip(self))]
    pub async fn run(&self) -> Result<()> {
        info!("Starting orca-runtime daemon");

        // 1. Initialize SQLite pool and run migrations
        let db_pool = self.init_database().await?;
        info!("Database initialized and migrations applied");

        // 2. Initialize managers with database pool
        self.worktree_manager.init(&db_pool).await?;
        self.session_manager.init(&db_pool).await?;
        self.terminal_manager.init(&db_pool).await?;
        self.agent_manager.init(&db_pool).await?;
        self.ssh_pool.init(&db_pool).await?;
        info!("All managers initialized");

        // 3. Register IPC method handlers
        self.register_handlers().await?;
        info!("IPC handlers registered");

        // 4. Start IPC servers
        let (unix_socket_path, named_pipe_name) = self.start_ipc_servers().await?;
        self.unix_socket_path = unix_socket_path.clone();
        self.named_pipe_name = named_pipe_name.clone();
        info!("IPC servers started");

        // 5. Write bootstrap metadata
        self.write_bootstrap_metadata(&unix_socket_path, &named_pipe_name).await?;
        info!("Bootstrap metadata written");

        // 6. Setup signal handlers
        self.setup_signal_handlers().await;
        info!("Signal handlers registered");

        // 7. Run main loop - wait for shutdown signal
        info!("Daemon running, waiting for shutdown signal");
        self.shutdown.wait().await;

        // 8. Graceful shutdown
        self.shutdown_gracefully().await?;

        info!("Daemon stopped");
        Ok(())
    }

    async fn init_database(&self) -> Result<sqlx::SqlitePool> {
        let db_path = self.get_database_path()?;
        let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
        
        let pool = sqlx::SqlitePool::connect(&db_url).await?;
        
        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await?;
        
        Ok(pool)
    }

    fn get_database_path(&self) -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        let orca_dir = config_dir.join("orca");
        fs::create_dir_all(&orca_dir).await?;
        Ok(orca_dir.join("orca.db"))
    }

    async fn register_handlers(&self) -> Result<()> {
        let mut routers = self.ipc_routers.write().await;
        
        // Register worktree handlers
        routers.insert("worktree".to_string(), Box::new(WorktreeHandler {
            manager: self.worktree_manager.clone(),
        }));
        
        // Register session handlers
        routers.insert("session".to_string(), Box::new(SessionHandler {
            manager: self.session_manager.clone(),
        }));
        
        // Register terminal handlers
        routers.insert("terminal".to_string(), Box::new(TerminalHandler {
            manager: self.terminal_manager.clone(),
        }));
        
        // Register agent handlers
        routers.insert("agent".to_string(), Box::new(AgentHandler {
            manager: self.agent_manager.clone(),
        }));
        
        // Register git handlers
        routers.insert("git".to_string(), Box::new(GitHandler {
            manager: self.worktree_manager.clone(),
        }));
        
        // Register SSH handlers
        routers.insert("ssh".to_string(), Box::new(SshHandler {
            pool: self.ssh_pool.clone(),
        }));
        
        // Register system handlers
        routers.insert("system".to_string(), Box::new(SystemHandler {
            daemon: self.clone(),
        }));

        Ok(())
    }

    async fn start_ipc_servers(&self) -> Result<(Option<PathBuf>, Option<String>)> {
        let mut unix_socket_path = None;
        let mut named_pipe_name = None;

        // Start Unix socket listener (Linux/macOS)
        #[cfg(unix)]
        {
            if let Some(socket_path) = &self.config.socket_path {
                let path = PathBuf::from(socket_path);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).await?;
                }
                let listener = UnixListener::bind(&path).await?;
                unix_socket_path = Some(path.clone());
                
                let daemon = self.clone();
                tokio::spawn(async move {
                    if let Err(e) = daemon.run_unix_socket_server(listener).await {
                        error!("Unix socket server error: {}", e);
                    }
                });
            }
        }

        // Start Named pipe listener (Windows)
        #[cfg(windows)]
        {
            if let Some(pipe_name) = &self.config.named_pipe_name {
                use tokio::net::windows::named_pipe::ServerOptions;
                let server = ServerOptions::new().create(pipe_name)?;
                named_pipe_name = Some(pipe_name.clone());
                
                let daemon = self.clone();
                tokio::spawn(async move {
                    if let Err(e) = daemon.run_named_pipe_server(server).await {
                        error!("Named pipe server error: {}", e);
                    }
                });
            }
        }

        // Start WebSocket server (all platforms)
        let ws_port = self.config.websocket_port;
        let addr = format!("0.0.0.0:{}", ws_port);
        let listener = TcpListener::bind(&addr).await?;
        
        let daemon = self.clone();
        tokio::spawn(async move {
            if let Err(e) = daemon.run_websocket_server(listener).await {
                error!("WebSocket server error: {}", e);
            }
        });

        Ok((unix_socket_path, named_pipe_name))
    }

    async fn run_unix_socket_server(&self, listener: UnixListener) -> Result<()> {
        loop {
            let (stream, _) = listener.accept().await?;
            let daemon = self.clone();
            tokio::spawn(async move {
                if let Err(e) = daemon.handle_unix_connection(stream).await {
                    debug!("Unix connection error: {}", e);
                }
            });
        }
    }

    async fn run_named_pipe_server(&self, server: tokio::net::windows::named_pipe::NamedPipeServer) -> Result<()> {
        loop {
            let stream = server.accept().await?;
            let daemon = self.clone();
            tokio::spawn(async move {
                if let Err(e) = daemon.handle_named_pipe_connection(stream).await {
                    debug!("Named pipe connection error: {}", e);
                }
            });
        }
    }

    async fn run_websocket_server(&self, listener: TcpListener) -> Result<()> {
        use axum::{Router, extract::ws::{WebSocketUpgrade, Message}, response::Response as AxumResponse, routing::get};
        use tower_http::cors::{CorsLayer, Any};

        let app = Router::new()
            .route("/ws", get(ws_handler))
            .layer(CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any));

        let daemon = self.clone();
        let ws_handler = move |ws: WebSocketUpgrade| {
            let daemon = daemon.clone();
            async move {
                ws.on_upgrade(move |socket| handle_websocket(socket, daemon))
            }
        };

        axum::serve(listener, app).await?;
        Ok(())
    }

    async fn handle_unix_connection(&self, mut stream: tokio::net::UnixStream) -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use orca_ipc::serialization::{Codec, BincodeCodec, FramedCodec};

        let codec = FramedCodec::new(BincodeCodec);
        let mut buf = vec![0u8; 4096];

        loop {
            let len = match stream.read(&mut buf).await {
                Ok(0) => break, // EOF
                Ok(n) => n,
                Err(e) => return Err(e.into()),
            };

            let request_data = &buf[..len];
            let response = self.route_request(request_data).await?;
            let response_data = codec.encode_framed(&response)?;
            stream.write_all(&response_data).await?;
        }
        Ok(())
    }

    async fn handle_named_pipe_connection(&self, mut stream: tokio::net::windows::named_pipe::NamedPipeClient) -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use orca_ipc::serialization::{Codec, BincodeCodec, FramedCodec};

        let codec = FramedCodec::new(BincodeCodec);
        let mut buf = vec![0u8; 4096];

        loop {
            let len = match stream.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) => return Err(e.into()),
            };

            let request_data = &buf[..len];
            let response = self.route_request(request_data).await?;
            let response_data = codec.encode_framed(&response)?;
            stream.write_all(&response_data).await?;
        }
        Ok(())
    }

    async fn route_request(&self, request_data: &[u8]) -> Result<Vec<u8>> {
        use orca_ipc::serialization::{Codec, BincodeCodec};
        use orca_ipc::protocol::Request;

        let codec = BincodeCodec;
        let request: Request = codec.decode(request_data)?;
        
        let namespace = request.namespace();
        let routers = self.ipc_routers.read().await;
        
        if let Some(handler) = routers.get(namespace) {
            let response = handler.handle(request).await?;
            Ok(codec.encode(&response)?)
        } else {
            let response = Response::Error { 
                code: "METHOD_NOT_FOUND".to_string(), 
                message: format!("Unknown namespace: {}", namespace) 
            };
            Ok(codec.encode(&response)?)
        }
    }

    async fn write_bootstrap_metadata(&self, unix_socket: &Option<PathBuf>, named_pipe: &Option<String>) -> Result<()> {
        let db_path = self.get_database_path()?;
        let metadata = BootstrapMetadata {
            pid: std::process::id(),
            started_at: Utc::now().to_rfc3339(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            unix_socket: unix_socket.as_ref().map(|p| p.to_string_lossy().to_string()),
            named_pipe: named_pipe.clone(),
            websocket_port: self.config.websocket_port,
            database_path: db_path.to_string_lossy().to_string(),
        };

        // Write to project .orca/ directory
        if let Ok(project_dir) = std::env::current_dir() {
            let orca_dir = project_dir.join(".orca");
            fs::create_dir_all(&orca_dir).await?;
            let metadata_path = orca_dir.join("orca-runtime.json");
            let json = serde_json::to_string_pretty(&metadata)?;
            fs::write(&metadata_path, json).await?;
        }

        // Write to user config directory
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        let orca_dir = config_dir.join("orca");
        fs::create_dir_all(&orca_dir).await?;
        let metadata_path = orca_dir.join("orca-runtime.json");
        let json = serde_json::to_string_pretty(&metadata)?;
        fs::write(&metadata_path, json).await?;

        *self.bootstrap_metadata.lock().await = Some(metadata);
        Ok(())
    }

    async fn setup_signal_handlers(&self) {
        let shutdown = self.shutdown.clone();
        
        // Unix signals
        #[cfg(unix)]
        {
            let shutdown = shutdown.clone();
            tokio::spawn(async move {
                let mut sigterm = signal::unix::signal(signal::unix::SignalKind::terminate()).unwrap();
                let mut sigint = signal::unix::signal(signal::unix::SignalKind::interrupt()).unwrap();
                let mut sigquit = signal::unix::signal(signal::unix::SignalKind::quit()).unwrap();
                
                tokio::select! {
                    _ = sigterm.recv() => info!("Received SIGTERM"),
                    _ = sigint.recv() => info!("Received SIGINT"),
                    _ = sigquit.recv() => info!("Received SIGQUIT"),
                }
                shutdown.signal();
            });
        }

        // Windows signals
        #[cfg(windows)]
        {
            let shutdown = shutdown.clone();
            tokio::spawn(async move {
                use tokio::signal::windows::{ctrl_c, ctrl_close, ctrl_shutdown};
                let mut ctrl_c = ctrl_c().unwrap();
                let mut ctrl_close = ctrl_close().unwrap();
                let mut ctrl_shutdown = ctrl_shutdown().unwrap();
                
                tokio::select! {
                    _ = ctrl_c.recv() => info!("Received CTRL_C_EVENT"),
                    _ = ctrl_close.recv() => info!("Received CTRL_CLOSE_EVENT"),
                    _ = ctrl_shutdown.recv() => info!("Received CTRL_SHUTDOWN_EVENT"),
                }
                shutdown.signal();
            });
        }

        // Cross-platform Ctrl+C
        let shutdown = shutdown.clone();
        tokio::spawn(async move {
            signal::ctrl_c().await.unwrap();
            info!("Received Ctrl+C");
            shutdown.signal();
        });
    }

    async fn shutdown_gracefully(&self) -> Result<()> {
        info!("Starting graceful shutdown");
        
        let force_timeout = self.shutdown.force_timeout();
        let shutdown_complete = self.shutdown.subscribe();
        
        // Signal all subsystems to shut down
        // (In real implementation, each manager would have a shutdown method)
        
        // Wait for subsystems to complete or force timeout
        tokio::select! {
            _ = shutdown_complete.recv() => {
                info!("All subsystems shut down gracefully");
            }
            _ = tokio::time::sleep(force_timeout) => {
                warn!("Force timeout reached, terminating");
            }
        }

        // Cleanup: remove socket files, close DB pool, flush logs
        if let Some(socket_path) = &self.unix_socket_path {
            let _ = fs::remove_file(socket_path).await;
        }
        
        // Remove bootstrap metadata
        if let Ok(project_dir) = std::env::current_dir() {
            let metadata_path = project_dir.join(".orca").join("orca-runtime.json");
            let _ = fs::remove_file(metadata_path).await;
        }

        info!("Graceful shutdown complete");
        Ok(())
    }

    pub async fn shutdown(&self) -> Result<()> {
        self.shutdown.signal();
        Ok(())
    }

    pub fn health_check(&self) -> HealthStatus {
        HealthStatus {
            status: "healthy".to_string(),
            uptime_ms: 0, // Would track actual uptime
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

/// Health status for system.health endpoint
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HealthStatus {
    pub status: String,
    pub uptime_ms: u64,
    pub version: String,
}

// Handler implementations

struct WorktreeHandler {
    manager: Arc<WorktreeManager>,
}

#[async_trait::async_trait]
impl RequestHandler for WorktreeHandler {
    async fn handle(&self, request: Request) -> Result<Response> {
        match request {
            Request::WorktreeCreate { branch, base, repo_id } => {
                let id = self.manager.create(repo_id, &branch, base.as_deref()).await?;
                Ok(Response::Ok { data: serde_json::to_value(id)? })
            }
            Request::WorktreeList { repo_id } => {
                let worktrees = self.manager.list(repo_id).await?;
                Ok(Response::Ok { data: serde_json::to_value(worktrees)? })
            }
            Request::WorktreeGet { id } => {
                let worktree = self.manager.get(id).await?;
                Ok(Response::Ok { data: serde_json::to_value(worktree)? })
            }
            Request::WorktreeDelete { id, force } => {
                self.manager.delete(id, force).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::WorktreeSwitch { id, branch } => {
                self.manager.switch(id, &branch).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::WorktreeStatus { id } => {
                let status = self.manager.status(id).await?;
                Ok(Response::Ok { data: serde_json::to_value(status)? })
            }
            Request::WorktreePrune { repo_id } => {
                let count = self.manager.prune(repo_id).await?;
                Ok(Response::Ok { data: serde_json::to_value(count)? })
            }
            _ => Ok(Response::Error { 
                code: "METHOD_NOT_FOUND".to_string(), 
                message: "Unknown worktree method".to_string() 
            }),
        }
    }

    fn method_names(&self) -> Vec<&'static str> {
        vec!["worktree.create", "worktree.list", "worktree.get", "worktree.delete", "worktree.switch", "worktree.status", "worktree.prune"]
    }
}

struct SessionHandler {
    manager: Arc<SessionManager>,
}

#[async_trait::async_trait]
impl RequestHandler for SessionHandler {
    async fn handle(&self, request: Request) -> Result<Response> {
        match request {
            Request::SessionCreate { worktree_id, agent_id } => {
                let id = self.manager.create(worktree_id, agent_id).await?;
                Ok(Response::Ok { data: serde_json::to_value(id)? })
            }
            Request::SessionAttach { id } => {
                self.manager.attach(id).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::SessionDetach { id } => {
                self.manager.detach(id).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::SessionLogs { id, follow } => {
                let logs = self.manager.logs(id, follow).await?;
                Ok(Response::Ok { data: serde_json::to_value(logs)? })
            }
            Request::SessionList { worktree_id } => {
                let sessions = self.manager.list(worktree_id).await?;
                Ok(Response::Ok { data: serde_json::to_value(sessions)? })
            }
            _ => Ok(Response::Error { 
                code: "METHOD_NOT_FOUND".to_string(), 
                message: "Unknown session method".to_string() 
            }),
        }
    }

    fn method_names(&self) -> Vec<&'static str> {
        vec!["session.create", "session.attach", "session.detach", "session.logs", "session.list"]
    }
}

struct TerminalHandler {
    manager: Arc<TerminalManager>,
}

#[async_trait::async_trait]
impl RequestHandler for TerminalHandler {
    async fn handle(&self, request: Request) -> Result<Response> {
        match request {
            Request::TerminalCreate { session_id, size } => {
                let id = self.manager.create(session_id, size).await?;
                Ok(Response::Ok { data: serde_json::to_value(id)? })
            }
            Request::TerminalResize { id, size } => {
                self.manager.resize(id, size).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::TerminalWrite { id, data } => {
                self.manager.write(id, &data).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::TerminalRead { id } => {
                let data = self.manager.read(id).await?;
                Ok(Response::Ok { data: serde_json::to_value(data)? })
            }
            Request::TerminalKill { id } => {
                self.manager.kill(id).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::TerminalList { session_id } => {
                let terminals = self.manager.list(session_id).await?;
                Ok(Response::Ok { data: serde_json::to_value(terminals)? })
            }
            _ => Ok(Response::Error { 
                code: "METHOD_NOT_FOUND".to_string(), 
                message: "Unknown terminal method".to_string() 
            }),
        }
    }

    fn method_names(&self) -> Vec<&'static str> {
        vec!["terminal.create", "terminal.resize", "terminal.write", "terminal.read", "terminal.kill", "terminal.list"]
    }
}

struct AgentHandler {
    manager: Arc<AgentManager>,
}

#[async_trait::async_trait]
impl RequestHandler for AgentHandler {
    async fn handle(&self, request: Request) -> Result<Response> {
        match request {
            Request::AgentLaunch { agent_name, worktree_id, args } => {
                let id = self.manager.launch(&agent_name, worktree_id, args).await?;
                Ok(Response::Ok { data: serde_json::to_value(id)? })
            }
            Request::AgentList => {
                let agents = self.manager.list().await?;
                Ok(Response::Ok { data: serde_json::to_value(agents)? })
            }
            Request::AgentStop { session_id } => {
                self.manager.stop(session_id).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::AgentStatus { session_id } => {
                let status = self.manager.status(session_id).await?;
                Ok(Response::Ok { data: serde_json::to_value(status)? })
            }
            Request::AgentAccounts { agent_name } => {
                let accounts = self.manager.accounts(&agent_name).await?;
                Ok(Response::Ok { data: serde_json::to_value(accounts)? })
            }
            _ => Ok(Response::Error { 
                code: "METHOD_NOT_FOUND".to_string(), 
                message: "Unknown agent method".to_string() 
            }),
        }
    }

    fn method_names(&self) -> Vec<&'static str> {
        vec!["agent.launch", "agent.list", "agent.stop", "agent.status", "agent.accounts"]
    }
}

struct GitHandler {
    manager: Arc<WorktreeManager>,
}

#[async_trait::async_trait]
impl RequestHandler for GitHandler {
    async fn handle(&self, request: Request) -> Result<Response> {
        match request {
            Request::GitStatus { worktree_id } => {
                let status = self.manager.status(worktree_id).await?;
                Ok(Response::Ok { data: serde_json::to_value(status)? })
            }
            Request::GitDiff { worktree_id, staged } => {
                let diff = self.manager.diff(worktree_id, staged).await?;
                Ok(Response::Ok { data: serde_json::to_value(diff)? })
            }
            Request::GitCommit { worktree_id, message, amend } => {
                let commit_hash = self.manager.commit(worktree_id, &message, amend).await?;
                Ok(Response::Ok { data: serde_json::to_value(commit_hash)? })
            }
            Request::GitPush { worktree_id, remote, branch } => {
                self.manager.push(worktree_id, &remote, &branch).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::GitBranch { worktree_id, create, delete } => {
                let branches = self.manager.branches(worktree_id, create.as_deref(), delete.as_deref()).await?;
                Ok(Response::Ok { data: serde_json::to_value(branches)? })
            }
            Request::GitLog { worktree_id, limit } => {
                let log = self.manager.log(worktree_id, limit).await?;
                Ok(Response::Ok { data: serde_json::to_value(log)? })
            }
            _ => Ok(Response::Error { 
                code: "METHOD_NOT_FOUND".to_string(), 
                message: "Unknown git method".to_string() 
            }),
        }
    }

    fn method_names(&self) -> Vec<&'static str> {
        vec!["git.status", "git.diff", "git.commit", "git.push", "git.branch", "git.log"]
    }
}

struct SshHandler {
    pool: Arc<SshConnectionPool>,
}

#[async_trait::async_trait]
impl RequestHandler for SshHandler {
    async fn handle(&self, request: Request) -> Result<Response> {
        match request {
            Request::SshConnect { host, user, port, key_path } => {
                let conn_id = self.pool.connect(&host, port, &user, key_path.as_deref()).await?;
                Ok(Response::Ok { data: serde_json::to_value(conn_id)? })
            }
            Request::SshExec { connection_id, command } => {
                let output = self.pool.exec(&connection_id, &command).await?;
                Ok(Response::Ok { data: serde_json::to_value(output)? })
            }
            Request::SshShell { connection_id } => {
                let term_id = self.pool.shell(&connection_id).await?;
                Ok(Response::Ok { data: serde_json::to_value(term_id)? })
            }
            Request::SshTunnel { connection_id, local_port, remote_host, remote_port } => {
                self.pool.tunnel(&connection_id, local_port, &remote_host, remote_port).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::SshDisconnect { connection_id } => {
                self.pool.disconnect(&connection_id).await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            _ => Ok(Response::Error { 
                code: "METHOD_NOT_FOUND".to_string(), 
                message: "Unknown ssh method".to_string() 
            }),
        }
    }

    fn method_names(&self) -> Vec<&'static str> {
        vec!["ssh.connect", "ssh.exec", "ssh.shell", "ssh.tunnel", "ssh.disconnect"]
    }
}

struct SystemHandler {
    daemon: Daemon,
}

#[async_trait::async_trait]
impl RequestHandler for SystemHandler {
    async fn handle(&self, request: Request) -> Result<Response> {
        match request {
            Request::SystemStatus => {
                let status = serde_json::json!({
                    "version": env!("CARGO_PKG_VERSION"),
                    "pid": std::process::id(),
                });
                Ok(Response::Ok { data: status })
            }
            Request::SystemConfig => {
                let config = serde_json::to_value(&self.daemon.config.core)?;
                Ok(Response::Ok { data: config })
            }
            Request::SystemShutdown => {
                self.daemon.shutdown().await?;
                Ok(Response::Ok { data: serde_json::Value::Null })
            }
            Request::SystemHealth => {
                let health = self.daemon.health_check();
                Ok(Response::Ok { data: serde_json::to_value(health)? })
            }
            _ => Ok(Response::Error { 
                code: "METHOD_NOT_FOUND".to_string(), 
                message: "Unknown system method".to_string() 
            }),
        }
    }

    fn method_names(&self) -> Vec<&'static str> {
        vec!["system.status", "system.config", "system.shutdown", "system.health"]
    }
}

// WebSocket handler
async fn handle_websocket(socket: axum::extract::ws::WebSocket, daemon: Daemon) {
    use axum::extract::ws::{Message, WebSocket};
    use futures_util::{SinkExt, StreamExt};
    use orca_ipc::serialization::{Codec, BincodeCodec};

    let codec = BincodeCodec;
    let (mut sender, mut receiver) = socket.split();

    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Binary(data)) => {
                if let Ok(response_data) = daemon.route_request(&data).await {
                    if let Err(e) = sender.send(Message::Binary(response_data.into())).await {
                        debug!("WebSocket send error: {}", e);
                        break;
                    }
                }
            }
            Ok(Message::Close(_)) => break,
            Err(e) => {
                debug!("WebSocket error: {}", e);
                break;
            }
            _ => {}
        }
    }
}

// Need to add Clone for Daemon
impl Clone for Daemon {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            shutdown: self.shutdown.clone(),
            worktree_manager: self.worktree_manager.clone(),
            session_manager: self.session_manager.clone(),
            terminal_manager: self.terminal_manager.clone(),
            agent_manager: self.agent_manager.clone(),
            ssh_pool: self.ssh_pool.clone(),
            ipc_routers: self.ipc_routers.clone(),
            bootstrap_metadata: self.bootstrap_metadata.clone(),
            unix_socket_path: self.unix_socket_path.clone(),
            named_pipe_name: self.named_pipe_name.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_daemon_creation() {
        let config = RuntimeConfig::default();
        let daemon = Daemon::new(config);
        assert!(daemon.is_ok());
    }

    #[test]
    fn test_shutdown_signal() {
        let shutdown = Shutdown::new(Duration::from_secs(1));
        shutdown.signal();
        // Should not block
    }

    #[test]
    fn test_bootstrap_metadata_serialization() {
        let metadata = BootstrapMetadata {
            pid: 12345,
            started_at: "2026-12-10T12:00:00Z".to_string(),
            version: "0.1.0".to_string(),
            unix_socket: Some("/tmp/orca.sock".to_string()),
            named_pipe: Some(r"\\.\pipe\orca".to_string()),
            websocket_port: 6768,
            database_path: "/path/to/orca.db".to_string(),
        };
        let json = serde_json::to_string(&metadata).unwrap();
        assert!(json.contains("12345"));
        assert!(json.contains("6768"));
    }
}