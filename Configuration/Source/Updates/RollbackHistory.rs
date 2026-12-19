//! # Air::Updates::RollbackHistory: bounded rollback list
//!
//! ## Contract
//!
//! - `RollbackHistory`: serializable list of previous-version backups
//!   (`versions`) with a `max_versions` cap.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct only; the cap is not
//!   enforced here; `UpdateManager` trims old entries and removes their
//!   backup directories.

use serde::{Deserialize, Serialize};

use super::RollbackState::Struct as RollbackState;

/// Rollback history for automatic and manual rollback.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct RollbackHistory {
	/// Previous versions available for rollback.
	pub(super) versions:Vec<RollbackState>,

	/// Maximum number of versions to keep.
	pub(super) max_versions:usize,
}
