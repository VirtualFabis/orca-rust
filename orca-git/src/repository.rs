//! Repository management with gix

use orca_core::{Result, RepositoryId, WorktreeId};
use gix::Repository as GixRepo;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tracing::{info, debug};
use async_trait::async_trait;

/// Repository wrapper around gix
pub struct Repository {
    inner: GixRepo,
    id: RepositoryId,
    path: PathBuf,
    url: Option<String>,
}

impl Repository {
    pub fn open(path: &Path) -> Result<Self> {
        let inner = GixRepo::open(path)?;
        let path = path.to_path_buf();
        let id = RepositoryId::new();
        Ok(Self { inner, id, path, url: None })
    }

    pub fn discover(path: &Path) -> Result<Vec<RepositoryId>> {
        let mut repos = Vec::new();
        Self::discover_recursive(path, &mut repos)?;
        Ok(repos)
    }

    fn discover_recursive(dir: &Path, repos: &mut Vec<RepositoryId>) -> Result<()> {
        if dir.join(".git").exists() {
            repos.push(RepositoryId::new());
        }
        
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() && !path.join(".git").exists() {
                Self::discover_recursive(&path, repos)?;
            }
        }
        Ok(())
    }

    pub fn id(&self) -> RepositoryId {
        self.id
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub fn worktrees(&self) -> Result<Vec<WorktreeId>> {
        let worktrees = self.inner.worktrees()?;
        Ok(worktrees.into_iter().map(|_| WorktreeId::new()).collect())
    }

    pub async fn discover(&self) -> Result<Vec<RepositoryId>> {
        // Async version would use tokio::task::spawn_blocking
        Self::discover(&self.path)
    }

    // Git operations

    pub fn status(&self) -> Result<gix::status::Outcome> {
        Ok(self.inner.status(gix::status::Options::default())?)
    }

    pub fn diff_working_tree(&self) -> Result<String> {
        let diff = self.inner.diff_working_tree()?;
        Ok(diff)
    }

    pub fn diff_staged(&self) -> Result<String> {
        let diff = self.inner.diff_staged()?;
        Ok(diff)
    }

    pub fn commit(&self, message: &str) -> Result<gix::ObjectId> {
        let commit_id = self.inner.commit(message)?;
        Ok(commit_id)
    }

    pub fn commit_amend(&self, message: &str) -> Result<gix::ObjectId> {
        let commit_id = self.inner.commit_amend(message)?;
        Ok(commit_id)
    }

    pub fn push(&self, remote: &str, branch: &str) -> Result<()> {
        self.inner.push(remote, branch)?;
        Ok(())
    }

    pub fn create_branch(&self, name: &str) -> Result<()> {
        self.inner.create_branch(name)?;
        Ok(())
    }

    pub fn delete_branch(&self, name: &str) -> Result<()> {
        self.inner.delete_branch(name)?;
        Ok(())
    }

    pub fn list_branches(&self) -> Result<Vec<String>> {
        let branches = self.inner.branches()?
            .into_iter()
            .map(|b| b.name().to_string())
            .collect();
        Ok(branches)
    }

    pub fn log(&self, limit: usize) -> Result<Vec<crate::CommitInfo>> {
        let commits = self.inner.log(limit)?;
        Ok(commits.into_iter().map(Into::into).collect())
    }

    pub fn switch_branch(&self, branch: &str) -> Result<()> {
        self.inner.switch_branch(branch)?;
        Ok(())
    }

    pub fn worktree_add(&self, path: &Path, branch: &str) -> Result<Worktree> {
        let worktree = self.inner.worktree_add(path, gix::worktree::add::Options {
            branch: Some(branch.to_string()),
            force: false,
            checkout: true,
            ..Default::default()
        })?;
        Ok(Worktree::new(worktree, self.id()))
    }
}

/// Repository manager for handling multiple repositories
pub struct RepositoryManager {
    repositories: Vec<Repository>,
}

impl RepositoryManager {
    pub fn new() -> Self {
        Self { repositories: Vec::new() }
    }

    pub fn add(&mut self, path: &Path) -> Result<RepositoryId> {
        let repo = Repository::open(path)?;
        let id = repo.id();
        self.repositories.push(repo);
        Ok(id)
    }

    pub fn remove(&mut self, id: RepositoryId) -> Result<()> {
        self.repositories.retain(|r| r.id() != id);
        Ok(())
    }

    pub fn list(&self) -> Vec<&Repository> {
        self.repositories.iter().collect()
    }

    pub fn get(&self, id: RepositoryId) -> Option<&Repository> {
        self.repositories.iter().find(|r| r.id() == id)
    }

    pub fn get_mut(&mut self, id: RepositoryId) -> Option<&mut Repository> {
        self.repositories.iter_mut().find(|r| r.id() == id)
    }
}

impl Default for RepositoryManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_repository_open() {
        let temp = TempDir::new().unwrap();
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(temp.path())
            .output()
            .unwrap();
        
        let repo = Repository::open(temp.path());
        assert!(repo.is_ok());
    }
}