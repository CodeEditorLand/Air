//! # LibraryAir::Updates::Contract::UpdateTelemetry: update operation telemetry record
//!
//! ## Contract
//!
//! - `ContractUpdateTelemetry`: `Serialize`/`Deserialize` record of one update
//!   operation with event id, current/target versions, channel, platform,
//!   operation, success, duration in milliseconds, optional download size,
//!   optional error message and timestamp.
//! - `MUST` round-trip through `serde` using the field names as keys; every
//!   field is public and no field carries a `serde(rename)`.
//!
//! ## Limits
//!
//! - A plain data record: it validates nothing, generates no id or timestamp
//!   itself and emits no events; `UpdateManager` owns construction and logging.

/// Serializable record of one update operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractUpdateTelemetry {
	/// Identifier for this telemetry event.
	pub event_id: String,

	/// Current version
	pub current_version: String,

	/// Target version
	pub target_version: String,

	/// Update channel
	pub channel: String,

	/// Platform identifier
	pub platform: String,

	/// Operation name (for example check, download, install, rollback).
	pub operation: String,

	/// Success or failure
	pub success: bool,

	/// Duration in milliseconds
	pub duration_ms: u64,

	/// Download size in bytes
	pub download_size: Option<u64>,

	/// Error message (if failed)
	pub error_message: Option<String>,

	/// Timestamp of the event
	pub timestamp: chrono::DateTime<chrono::Utc>,
}

use serde::{Deserialize, Serialize};
