//! ID generation and domain-specific ID types

use serde::{Deserialize, Serialize};
use std::fmt;
use std::time::SystemTime;
use ulid::Ulid;

/// Generic ID wrapper using ULID for monotonic, sortable IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(Ulid);

impl Id {
    /// Generate a new ULID
    pub fn new() -> Self {
        Self(Ulid::new())
    }

    /// Create from raw ULID
    pub fn from_ulid(ulid: Ulid) -> Self {
        Self(ulid)
    }

    /// Get the inner ULID
    pub fn as_ulid(&self) -> Ulid {
        self.0
    }

    /// Get the timestamp component
    pub fn timestamp(&self) -> u64 {
        self.0.datetime()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }
}

impl Default for Id {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Ulid> for Id {
    fn from(ulid: Ulid) -> Self {
        Self(ulid)
    }
}

impl From<Id> for Ulid {
    fn from(id: Id) -> Self {
        id.0
    }
}

/// Domain-specific ID types for type safety
macro_rules! define_id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Id);

        impl $name {
            pub fn new() -> Self {
                Self(Id::new())
            }

            pub fn from_id(id: Id) -> Self {
                Self(id)
            }

            pub fn as_id(&self) -> Id {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<Id> for $name {
            fn from(id: Id) -> Self {
                Self(id)
            }
        }

        impl From<$name> for Id {
            fn from(id: $name) -> Self {
                id.0
            }
        }
    };
}

define_id_type!(WorktreeId);
define_id_type!(SessionId);
define_id_type!(TerminalId);
define_id_type!(AgentId);
define_id_type!(RepositoryId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_id_generation() {
        let id1 = Id::new();
        let id2 = Id::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_id_ordering() {
        let id1 = Id::new();
        std::thread::sleep(std::time::Duration::from_millis(1));
        let id2 = Id::new();
        assert!(id1.timestamp() <= id2.timestamp());
    }

    #[test]
    fn test_domain_ids() {
        let wt_id = WorktreeId::new();
        let sess_id = SessionId::new();
        let term_id = TerminalId::new();
        let agent_id = AgentId::new();
        let repo_id = RepositoryId::new();

        assert_ne!(wt_id.as_id(), sess_id.as_id());
        assert_ne!(term_id.as_id(), agent_id.as_id());
    }

    #[test]
    fn test_id_serialization() {
        let id = Id::new();
        let json = serde_json::to_string(&id).unwrap();
        let deserialized: Id = serde_json::from_str(&json).unwrap();
        assert_eq!(id, deserialized);
    }
}