//! PTY management

use crate::Error;
use orca_core::{Result, TerminalId, TerminalSize};
use async_trait::async_trait;
use portable_pty::{CommandBuilder, PtyPair, PtySize, native_pty_system};
use std::sync::Arc;
use tokio::sync::Mutex;

/// PTY manager
pub struct PtyManager {
    pty_system: Arc<dyn portable_pty::PtySystem + Send + Sync>,
}

impl PtyManager {
    pub fn new() -> Self {
        Self { pty_system: native_pty_system() }
    }

    pub async fn spawn(&self, shell: &str, args: &[String], size: TerminalSize) -> Result<PtyHandle> {
        let pair = self.pty_system.openpty(PtySize {
            rows: size.rows,
            cols: size.cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        let mut cmd = CommandBuilder::new(shell);
        cmd.args(args);
        
        let child = pair.slave.spawn_command(cmd)?;
        let handle = PtyHandle::new(pair, child);
        Ok(handle)
    }
}

impl Default for PtyManager {
    fn default() -> Self {
        Self::new()
    }
}

/// PTY handle
pub struct PtyHandle {
    pair: PtyPair,
    child: Box<dyn portable_pty::Child + Send + Sync>,
}

impl PtyHandle {
    fn new(pair: PtyPair, child: Box<dyn portable_pty::Child + Send + Sync>) -> Self {
        Self { pair, child }
    }

    pub async fn write(&mut self, data: &[u8]) -> Result<()> {
        use tokio::io::AsyncWriteExt;
        self.pair.master.write_all(data).await?;
        Ok(())
    }

    pub async fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        use tokio::io::AsyncReadExt;
        let n = self.pair.master.read(buf).await?;
        Ok(n)
    }

    pub async fn resize(&self, size: TerminalSize) -> Result<()> {
        self.pair.master.resize(PtySize {
            rows: size.rows,
            cols: size.cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        Ok(())
    }

    pub async fn kill(&mut self) -> Result<()> {
        self.child.kill()?;
        Ok(())
    }
}