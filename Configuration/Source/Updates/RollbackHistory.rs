//! # Air::Updates::RollbackHistory: bounded rollback list
//!
//! ## What this is
//!
//! The serializable rollback history for automatic and manual rollback:
//! previous-version backups with a maximum version cap and cleanup of old
//! entries.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the updater owns
//!   trimming and restoration.

use serde::{Deserialize, Serialize};

use super::RollbackState::Struct as RollbackState;

/// Rollback history for automatic and manual rollback
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct RollbackHistory {
	/// Previous versions available for rollback
	pub(super) versions:Vec<RollbackState>,

	/// Maximum number of versions to keep
	pub(super) max_versions:usize,
}
