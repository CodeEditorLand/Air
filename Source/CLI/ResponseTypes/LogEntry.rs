//! # crate::CLI::ResponseTypes::LogEntry: Single structured log line.
//!
//! ## What this is
//!
//! Single structured log line.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json;

/// Single structured log line.
#[derive(Debug, Serialize, Deserialize)]
pub struct LogEntry {
	pub timestamp:DateTime<Utc>,

	pub level:String,

	pub service:Option<String>,

	pub message:String,

	pub context:Option<serde_json::Value>,
}
