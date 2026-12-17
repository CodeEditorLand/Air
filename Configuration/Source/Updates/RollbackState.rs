//! # Air::Updates::RollbackState: one version backup
//!
//! ## What this is
//!
//! The serializable metadata needed to restore one previous version: version,
//! backup path, UTC timestamp and integrity checksum.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the updater owns
//!   verification and restoration.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub version:String,

	pub backup_path:PathBuf,

	pub timestamp:chrono::DateTime<chrono::Utc>,

	pub checksum:String,
}
