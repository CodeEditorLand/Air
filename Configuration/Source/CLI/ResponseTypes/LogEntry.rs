//! # LibraryAir::CLI::ResponseTypes::LogEntry: single structured log line
//!
//! ## Contract
//!
//! - `ResponseTypesLogEntry`: serializable log line with timestamp, level,
//!   optional service, message and optional JSON context.
//! - `MUST` serialize with the serde field names `timestamp`, `level`,
//!   `service`, `message` and `context`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns log capture and
//!   formatting.

/// One structured log line.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesLogEntry {
	/// UTC timestamp of the log line.
	pub timestamp: DateTime<Utc>,

	/// Log level string.
	pub level: String,

	/// Service that emitted the line, when known.
	pub service: Option<String>,

	/// Log message text.
	pub message: String,

	/// Optional structured context as JSON.
	pub context: Option<serde_json::Value>,
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json;
