//! # Air::Logging::StructuredLogEntry: a validated log record
//!
//! ## What this is
//!
//! The serializable structured log entry: timestamp, level, message, optional
//! request/trace/span/user ids, operation and metadata map, with `Validate`.
//!
//! ## What it refuses
//!
//! - An empty level or message: `Validate` returns a `Result` error.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{Result, dev_log};

/// Structured log entry for validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredLogEntry {
	pub Timestamp:u64,

	pub Level:String,

	pub Message:String,

	#[serde(rename = "RequestId")]
	pub RequestID:Option<String>,

	#[serde(rename = "TraceId")]
	pub TraceID:Option<String>,

	#[serde(rename = "SpanID")]
	pub SpanID:Option<String>,

	pub Operation:Option<String>,

	#[serde(rename = "UserId")]
	pub UserID:Option<String>,

	pub Metadata:HashMap<String, String>,
}

impl StructuredLogEntry {
	/// Validate log entry structure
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
			// Max 10KB message
			return Err("log message too large".into());
		}

		Ok(())
	}
}
