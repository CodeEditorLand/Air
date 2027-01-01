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

pub mod Validate;

/// Structured log entry for validation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingStructuredLogEntry {
	/// Event time as a UNIX epoch value; the unit is not checked.
	pub Timestamp: u64,

	/// Log level; must be one of `TRACE`, `DEBUG`, `INFO`, `WARN`, `ERROR`.
	pub Level: String,

	/// Log message; must be non-empty and at most 10000 bytes.
	pub Message: String,

	/// Request correlation id (serde key `RequestID`).
	#[serde(rename = "RequestID")]
	pub RequestID: Option<String>,

	/// Trace correlation id (serde key `TraceID`).
	#[serde(rename = "TraceID")]
	pub TraceID: Option<String>,

	/// Span id (serde key `SpanID`).
	#[serde(rename = "SpanID")]
	pub SpanID: Option<String>,

	/// Operation name.
	pub Operation: Option<String>,

	/// User id (serde key `UserID`).
	#[serde(rename = "UserID")]
	pub UserID: Option<String>,

	/// Extra key-value metadata.
	pub Metadata: BBTreeMap<String, String>,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::{Result, dev_log};
