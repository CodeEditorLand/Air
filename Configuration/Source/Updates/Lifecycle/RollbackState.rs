//! # LibraryAir::Updates::Lifecycle::RollbackState: one version backup
//!
//! ## Contract
//!
//! - `LifecycleRollbackState`: serializable metadata needed to restore one
//!   previous version: `version`, `backup_path`, `timestamp` and `checksum`.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct only; `UpdateManager` owns
//!   verification and restoration.

/// Rollback point created before applying an update.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleRollbackState {
	/// Version being backed up.
	pub version: String,

	/// Directory containing the backup.
	pub backup_path: PathBuf,

	/// UTC time at which the backup was created.
	pub timestamp: chrono::DateTime<chrono::Utc>,

	/// SHA-256 checksum of the backup directory contents.
	pub checksum: String,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
