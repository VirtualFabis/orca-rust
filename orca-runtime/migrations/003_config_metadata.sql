-- Migration 003: config and metadata tables

CREATE TABLE config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    scope TEXT NOT NULL DEFAULT 'global', -- 'global', 'repository', 'worktree'
    scope_id TEXT, -- repository_id or worktree_id when scope is not global
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_config_scope ON config(scope, scope_id);

CREATE TABLE metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- SSH known hosts
CREATE TABLE ssh_known_hosts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    host TEXT NOT NULL,
    key_type TEXT NOT NULL,
    key TEXT NOT NULL,
    added_at TEXT NOT NULL,
    UNIQUE(host, key_type)
);

CREATE INDEX idx_ssh_known_hosts_host ON ssh_known_hosts(host);