//! PTY management with portable-pty

use orca_core::{Result, TerminalSize};
use portable_pty::{CommandBuilder, PtyPair, PtySize, native_pty_system, MasterPty, SlavePty};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::{PtyHandle, TerminalBuffer};
use tracing::{info, debug, warn};
use crate::buffer::Cell;

/// PTY manager for spawning and managing PTYs
pub struct PtyManager {
    pty_system: Box<dyn portable_pty::PtySystem + Send + Sync>,
}

impl PtyManager {
    pub fn new() -> Result<Self> {
        let pty_system = native_pty_system();
        Ok(Self { pty_system })
    }

    /// Spawn a new PTY with the given command
    pub fn spawn(&self, program: &str, args: &[String], size: PtySize) -> Result<PtyHandle> {
        let pair = self.pty_system.openpty(size)?;
        
        let mut cmd = CommandBuilder::new(program);
        cmd.args(args);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        
        let child = pair.slave.spawn_command(cmd)?;
        let pid = child.process_id();
        
        let reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        
        let handle = PtyHandle::new(reader, writer, pid);
        
        info!("Spawned PTY with pid {:?} for command: {}", pid, program);
        Ok(handle)
    }

    /// Get the PTY system name
    pub fn system_name(&self) -> &'static str {
        self.pty_system.name()
    }
}

impl Default for PtyManager {
    fn default() -> Self {
        Self::new().unwrap()
    }
}

/// Terminal instance with PTY and buffer
pub struct Terminal {
    pub id: String,
    pub pty: Arc<Mutex<PtyHandle>>,
    pub buffer: Arc<Mutex<TerminalBuffer>>,
    pub size: TerminalSize,
}

impl Terminal {
    pub fn new(id: String, pty: PtyHandle, size: TerminalSize) -> Self {
        let buffer = TerminalBuffer::new(10000);
        Self {
            id,
            pty: Arc::new(Mutex::new(pty)),
            buffer: Arc::new(Mutex::new(buffer)),
            size,
        }
    }

    pub async fn resize(&self, size: TerminalSize) -> Result<()> {
        let mut pty = self.pty.lock().await;
        pty.resize(size.into()).await?;
        let mut buffer = self.buffer.lock().unwrap();
        buffer.resize(size.rows, size.cols);
        self.size = size;
        Ok(())
    }

    pub async fn write(&self, data: &[u8]) -> Result<()> {
        let mut pty = self.pty.lock().await;
        pty.writer().write_all(data).await?;
        Ok(())
    }

    pub async fn read(&self) -> Result<Vec<u8>> {
        let mut pty = self.pty.lock().await;
        let mut buf = vec![0u8; 4096];
        let n = pty.reader().read(&mut buf).await?;
        Ok(buf[..n].to_vec())
    }

    pub async fn kill(&self) -> Result<()> {
        let mut pty = self.pty.lock().await;
        pty.kill().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pty_manager_creation() {
        let manager = PtyManager::new();
        assert!(manager.is_ok());
    }
}