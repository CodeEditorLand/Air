//! # Air::Updates::UpdateTelemetry: update operation telemetry
//!
//! ## What this is
//!
//! The serializable record of one update operation (check, download, install,
//! rollback): event id, current/target versions, channel, platform, success,
//! duration, download size and optional error.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the updater owns
//!   emitting events.

use serde::{Deserialize, Serialize};

/// Update telemetry data for analytics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Unique telemetry event ID
	pub event_id:String,

	/// Current version
	pub current_version:String,

	/// Target version
	pub target_version:String,

	/// Update channel
	pub channel:String,

	/// Platform identifier
	pub platform:String,

	/// Operation type (check, download, install, rollback)
	pub operation:String,

	/// Success or failure
	pub success:bool,

	/// Duration in milliseconds
	pub duration_ms:u64,

	/// Download size in bytes
	pub download_size:Option<u64>,

	/// Error message (if failed)
	pub error_message:Option<String>,

	/// Timestamp of the event
	pub timestamp:chrono::DateTime<chrono::Utc>,
}
