//! Worktree management with gix and SQLite persistence

use orca_core::{Result, WorktreeId, RepositoryId, WorktreeStatus};
use orca_git::{Repository, Worktree as GitWorktree};
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{info, debug, warn};
use async_trait::async_trait;
use gix::Repository as GixRepo;

/// Worktree record in database
#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct WorktreeRecord {
    pub id: String,
    pub repository_id: String,
    pub path: String,
    pub branch: String,
    pub base_branch: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Worktree manager
pub struct WorktreeManager {
    config: orca_core::Config,
    pool: Option<Arc<SqlitePool>>,
}

impl WorktreeManager {
    pub fn new(config: orca_core::Config) -> Result<Self> {
        Ok(Self { config, pool: None })
    }

    pub async fn init(&mut self, pool: &SqlitePool) -> Result<()> {
        self.pool = Some(Arc::new(pool.clone()));
        Ok(())
    }

    /// Create a new worktree
    pub async fn create(&self, repo_id: RepositoryId, branch: &str, base: Option<&str>) -> Result<WorktreeId> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        // Get repository from database
        let repo_record = sqlx::query!("SELECT path FROM repositories WHERE id = ?", repo_id.as_str())
            .fetch_one(pool.as_ref())
            .await?;
        
        let repo_path = PathBuf::from(&repo_record.path);
        let repo = GixRepo::open(&repo_path)?;
        
        // Determine base commit/branch
        let base_ref = base.unwrap_or("HEAD");
        let base_commit = repo.rev_parse_single(base_ref)?.object()?.peel_to_commit_in_place()?.id();
        
        // Create worktree path
        let worktrees_dir = repo_path.join(".git").join("worktrees");
        let worktree_name = format!("{}-{}", branch.replace('/', "-"), uuid::Uuid::new_v4().simple());
        let worktree_path = repo_path.parent().unwrap().join(&worktree_name);
        
        // Create worktree using gix
        let _worktree = repo.worktree_add(&worktree_path, gix::worktree::add::Options {
            branch: Some(branch.to_string()),
            force: false,
            checkout: true,
            ..Default::default()
        })?;
        
        let worktree_id = WorktreeId::new();
        let now = chrono::Utc::now().to_rfc3339();
        
        // Insert into database
        sqlx::query!(
            r#"INSERT INTO worktrees (id, repository_id, path, branch, base_branch, status, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, 'active', ?, ?)"#,
            worktree_id.as_str(),
            repo_id.as_str(),
            worktree_path.to_string_lossy().to_string(),
            branch,
            base,
            now,
            now
        )
        .execute(pool.as_ref())
        .await?;
        
        info!("Created worktree {} at {}", worktree_id, worktree_path.display());
        Ok(worktree_id)
    }

    /// List worktrees, optionally filtered by repository
    pub async fn list(&self, repo_id: Option<RepositoryId>) -> Result<Vec<WorktreeRecord>> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let worktrees = if let Some(repo_id) = repo_id {
            sqlx::query_as!(
                WorktreeRecord,
                r#"SELECT id, repository_id, path, branch, base_branch, status, created_at, updated_at
                   FROM worktrees WHERE repository_id = ? AND status != 'deleted'"#,
                repo_id.as_str()
            )
            .fetch_all(pool.as_ref())
            .await?
        } else {
            sqlx::query_as!(
                WorktreeRecord,
                r#"SELECT id, repository_id, path, branch, base_branch, status, created_at, updated_at
                   FROM worktrees WHERE status != 'deleted'"#
            )
            .fetch_all(pool.as_ref())
            .await?
        };
        
        // Verify paths exist and mark stale ones
        for wt in &worktrees {
            if !PathBuf::from(&wt.path).exists() {
                warn!("Worktree {} path does not exist: {}", wt.id, wt.path);
                sqlx::query!("UPDATE worktrees SET status = 'stale' WHERE id = ?", &wt.id)
                    .execute(pool.as_ref())
                    .await?;
            }
        }
        
        Ok(worktrees)
    }

    /// Get a specific worktree
    pub async fn get(&self, id: WorktreeId) -> Result<WorktreeRecord> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let worktree = sqlx::query_as!(
            WorktreeRecord,
            r#"SELECT id, repository_id, path, branch, base_branch, status, created_at, updated_at
               FROM worktrees WHERE id = ?"#,
            id.as_str()
        )
        .fetch_one(pool.as_ref())
        .await?;
        
        // Verify path exists
        if !PathBuf::from(&worktree.path).exists() {
            return Err(anyhow::anyhow!("Worktree path does not exist: {}", worktree.path).into());
        }
        
        Ok(worktree)
    }

    /// Delete a worktree
    pub async fn delete(&self, id: WorktreeId, force: bool) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let worktree = self.get(id).await?;
        let repo_record = sqlx::query!("SELECT path FROM repositories WHERE id = ?", &worktree.repository_id)
            .fetch_one(pool.as_ref())
            .await?;
        
        let repo_path = PathBuf::from(&repo_record.path);
        let repo = GixRepo::open(&repo_path)?;
        
        // Remove worktree using gix
        repo.worktree_remove(&worktree.path, gix::worktree::remove::Options {
            force,
            ..Default::default()
        })?;
        
        if force {
            sqlx::query!("DELETE FROM worktrees WHERE id = ?", id.as_str())
                .execute(pool.as_ref())
                .await?;
        } else {
            sqlx::query!("UPDATE worktrees SET status = 'deleted', updated_at = ? WHERE id = ?", 
                chrono::Utc::now().to_rfc3339(), id.as_str())
                .execute(pool.as_ref())
                .await?;
        }
        
        info!("Deleted worktree {}", id);
        Ok(())
    }

    /// Switch worktree to a different branch
    pub async fn switch(&self, id: WorktreeId, branch: &str) -> Result<()> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let worktree = self.get(id).await?;
        let repo = GixRepo::open(&worktree.path)?;
        
        // Switch branch
        repo.switch_branch(branch)?;
        
        // Update database
        sqlx::query!("UPDATE worktrees SET branch = ?, updated_at = ? WHERE id = ?", 
            branch, chrono::Utc::now().to_rfc3339(), id.as_str())
            .execute(pool.as_ref())
            .await?;
        
        info!("Switched worktree {} to branch {}", id, branch);
        Ok(())
    }

    /// Get worktree status
    pub async fn status(&self, id: WorktreeId) -> Result<WorktreeStatus> {
        let worktree = self.get(id).await?;
        let repo = GixRepo::open(&worktree.path)?;
        
        let status = repo.status(gix::status::Options::default())?;
        
        let mut modified_files = Vec::new();
        let mut untracked_files = Vec::new();
        
        for entry in status.iter() {
            let path = entry.path().to_string_lossy().to_string();
            match entry.status() {
                gix::status::entry::Status::Modified(_) => modified_files.push(path),
                gix::status::entry::Status::Added(_) => modified_files.push(path),
                gix::status::entry::Status::Deleted(_) => modified_files.push(path),
                gix::status::entry::Status::Untracked => untracked_files.push(path),
                _ => {}
            }
        }
        
        // Get ahead/behind count
        let (ahead, behind) = self.get_ahead_behind(&repo, &worktree.branch).await?;
        
        Ok(WorktreeStatus {
            is_clean: modified_files.is_empty() && untracked_files.is_empty(),
            ahead,
            behind,
            untracked_files,
            modified_files,
        })
    }

    /// Prune stale worktrees
    pub async fn prune(&self, repo_id: RepositoryId) -> Result<usize> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow::anyhow!("Database not initialized"))?;
        
        let repo_record = sqlx::query!("SELECT path FROM repositories WHERE id = ?", repo_id.as_str())
            .fetch_one(pool.as_ref())
            .await?;
        
        let repo_path = PathBuf::from(&repo_record.path);
        let repo = GixRepo::open(&repo_path)?;
        
        // Prune using gix
        let pruned = repo.worktree_prune(gix::worktree::prune::Options::default())?;
        
        // Clean up database orphans
        let result = sqlx::query!("DELETE FROM worktrees WHERE repository_id = ? AND status = 'stale'", repo_id.as_str())
            .execute(pool.as_ref())
            .await?;
        
        info!("Pruned {} worktrees for repository {}", pruned, repo_id);
        Ok(result.rows_affected() as usize)
    }

    // Git operations

    /// Get git diff
    pub async fn diff(&self, id: WorktreeId, staged: bool) -> Result<String> {
        let worktree = self.get(id).await?;
        let repo = GixRepo::open(&worktree.path)?;
        
        let diff = if staged {
            repo.diff_staged()?
        } else {
            repo.diff_working_tree()?
        };
        
        Ok(diff)
    }

    /// Create a commit
    pub async fn commit(&self, id: WorktreeId, message: &str, amend: bool) -> Result<String> {
        let worktree = self.get(id).await?;
        let repo = GixRepo::open(&worktree.path)?;
        
        let commit_id = if amend {
            repo.commit_amend(message)?
        } else {
            repo.commit(message)?
        };
        
        Ok(commit_id.to_string())
    }

    /// Push to remote
    pub async fn push(&self, id: WorktreeId, remote: &str, branch: &str) -> Result<()> {
        let worktree = self.get(id).await?;
        let repo = GixRepo::open(&worktree.path)?;
        
        repo.push(remote, branch)?;
        Ok(())
    }

    /// List/manage branches
    pub async fn branches(&self, id: WorktreeId, create: Option<&str>, delete: Option<&str>) -> Result<Vec<String>> {
        let worktree = self.get(id).await?;
        let repo = GixRepo::open(&worktree.path)?;
        
        if let Some(branch) = create {
            repo.create_branch(branch)?;
        }
        
        if let Some(branch) = delete {
            repo.delete_branch(branch)?;
        }
        
        let branches = repo.list_branches()?;
        Ok(branches)
    }

    /// Get git log
    pub async fn log(&self, id: WorktreeId, limit: usize) -> Result<Vec<CommitInfo>> {
        let worktree = self.get(id).await?;
        let repo = GixRepo::open(&worktree.path)?;
        
        let commits = repo.log(limit)?;
        Ok(commits)
    }

    async fn get_ahead_behind(&self, repo: &GixRepo, branch: &str) -> Result<(usize, usize)> {
        // Simplified - would need actual implementation
        Ok((0, 0))
    }
}

/// Commit info for git log
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CommitInfo {
    pub hash: String,
    pub author: String,
    pub email: String,
    pub date: String,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_worktree_manager_creation() {
        let config = orca_core::Config::default();
        let manager = WorktreeManager::new(config);
        assert!(manager.is_ok());
    }
}