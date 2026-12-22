//! # LibraryAir::Logging::StructuredLogEntry: a validated log record
//!
//! ## Contract
//!
//! - `StructuredLogEntry`: serializable log record with `Timestamp`, `Level`,
//!   `Message`, optional request/trace/span/user ids, `Operation` and a
//!   `Metadata` map.
//! - `StructuredLogEntry::Validate(&self) -> Result<()>`: refuses an empty
//!   `Level` or `Message`, a `Level` outside `TRACE`, `DEBUG`, `INFO`, `WARN`
//!   and `ERROR`, and a `Message` longer than 10000 bytes.
//! - Refuses `<Entry>` with an empty or unknown `Level` or an empty or
//!   oversized `Message` when `Validate` returns `AirError::Internal`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Validate` measures `Message` in bytes, not characters.
//! - `Validate` does not check `Timestamp`, the ids, `Operation` or `Metadata`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{Result, dev_log};

/// Structured log entry for validation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredLogEntry {

	/// Event time as a UNIX epoch value; the unit is not checked.
	pub Timestamp:u64,

	/// Log level; must be one of `TRACE`, `DEBUG`, `INFO`, `WARN`, `ERROR`.
	pub Level:String,

	/// Log message; must be non-empty and at most 10000 bytes.
	pub Message:String,

	/// Request correlation id (serde key `RequestId`).
	#[serde(rename = "RequestId")]
	pub RequestID:Option<String>,

	/// Trace correlation id (serde key `TraceId`).
	#[serde(rename = "TraceId")]
	pub TraceID:Option<String>,

	/// Span id (serde key `SpanID`).
	#[serde(rename = "SpanID")]
	pub SpanID:Option<String>,

	/// Operation name.
	pub Operation:Option<String>,

	/// User id (serde key `UserId`).
	#[serde(rename = "UserId")]
	pub UserID:Option<String>,

	/// Extra key-value metadata.
	pub Metadata:HashMap<String, String>,
}

impl StructuredLogEntry {

	/// Refuse an empty or unknown `Level`, an empty `Message`, or a
	/// `Message` longer than 10000 bytes.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` for the first failed check.
	pub fn Validate(&self) -> Result<()> {
		if self.Level.is_empty() {
			return Err("log level cannot be empty".into());
		}

		if self.Message.is_empty() {
			return Err("log message cannot be empty".into());
		}

		if !["TRACE", "DEBUG", "INFO", "WARN", "ERROR"]
			.contains(&self.Level.as_str())

		{
			return Err(format!("invalid log level: {}", self.Level).into());
		}

		if self.Message.len() > 10000 {
			// 10000 bytes
			return Err("log message too large".into());
		}

		Ok(())
	}
}
