//! # orca-integration
//!
//! Integration tests for orca-rust

#[cfg(test)]
mod tests {
    use orca_core::{Id, WorktreeId, SessionId};

    #[test]
    fn test_workspace_compiles() {
        // This test verifies all crates compile together
        let _id = Id::new();
        let _wt_id = WorktreeId::new();
        let _sess_id = SessionId::new();
    }
}