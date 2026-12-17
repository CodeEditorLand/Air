//! # Air::Logging::LogContext: structured log context
//!
//! ## What this is
//!
//! The serializable logging context: request id, trace id, span id, optional
//! user and session ids and metadata map, with wire keys `RequestId`,
//! `TraceId`, `SpanID`, `UserId`, `SessionId`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the logger owns
//!   propagation.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Result, Utility::GenerateRequestID, dev_log};

/// Context for structured logging with request IDs and metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogContext {
	#[serde(rename = "RequestId")]
	pub RequestID:String,

	#[serde(rename = "TraceId")]
	pub TraceID:String,

	#[serde(rename = "SpanID")]
	pub SpanID:String,

	#[serde(rename = "UserId")]
	pub UserID:Option<String>,

	#[serde(rename = "SessionId")]
	pub SessionID:Option<String>,

	pub Operation:String,

	pub Metadata:HashMap<String, String>,
}

impl LogContext {
	/// Create a new log context
	pub fn New(Operation:impl Into<String>) -> Self {
		let RequestID = crate::Utility::GenerateRequestID();

		let TraceID = crate::Utility::GenerateRequestID();

		let SpanID = uuid::Uuid::new_v4().to_string();

		Self {
			RequestID,

			TraceID,

			SpanID,

			UserID:None,

			SessionID:None,

			Operation:Operation.into(),

			Metadata:HashMap::new(),
		}
	}

	/// Validate log context for required fields
	pub fn Validate(&self) -> Result<()> {
		if self.RequestID.is_empty() {
			return Err("RequestId cannot be empty".into());
		}

		if self.TraceID.is_empty() {
			return Err("TraceId cannot be empty".into());
		}

		if self.Operation.is_empty() {
			return Err("Operation cannot be empty".into());
		}

		Ok(())
	}

	/// Set user ID in context
	pub fn WithUserID(mut self, UserID:String) -> Self {
		self.UserID = Some(UserID);

		self
	}

	/// Set session ID in context
	pub fn WithSessionID(mut self, SessionID:String) -> Self {
		self.SessionID = Some(SessionID);

		self
	}

	/// Add metadata to context
	pub fn WithMetadata(mut self, Key:String, Value:String) -> Self {
		self.Metadata.insert(Key, Value);

		self
	}

	/// Add multiple metadata entries
	pub fn WithMetadataMap(mut self, Metadata:HashMap<String, String>) -> Self {
		self.Metadata.extend(Metadata);

		self
	}
}

thread_local! {

	static LOG_CONTEXT: std::cell::RefCell<Option<LogContext>> = std::cell::RefCell::new(None);
}

pub fn SetLogContext(Context:LogContext) {
	match Context.Validate() {
		Err(e) => {
			dev_log!(
				"air",
				"error: [Logging] Invalid log context provided: {:?}",
				e
			);

			return;
		},

		Ok(_) => {},
	}

	LOG_CONTEXT.with(|ctx| {
		*ctx.borrow_mut() = Some(Context);
	});
}

/// Get the current log context
pub fn GetLogContext() -> Option<LogContext> {
	LOG_CONTEXT.with(|Context| Context.borrow().clone())
}

/// Clear the log context for the current thread
pub fn ClearLogContext() {
	LOG_CONTEXT.with(|Context| {
		*Context.borrow_mut() = None;
	});
}
