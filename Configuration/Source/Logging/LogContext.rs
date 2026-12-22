//! # LibraryAir::Logging::LogContext: structured log context
//!
//! ## Contract
//!
//! - `LogContext { RequestID, TraceID, SpanID, UserID, SessionID, Operation,
//!   Metadata }`: serializable context with serde keys `RequestId`, `TraceId`,
//!   `SpanID`, `UserId`, `SessionId`, `Operation` and `Metadata`.
//! - `LogContext::New(<Operation>) -> Self`: generates UUID v4 request, trace
//!   and span ids, empty metadata and no user or session id.
//! - `LogContext::Validate(&self) -> Result<()>`: refuses an empty `RequestID`,
//!   `TraceID` or `Operation`.
//! - `WithUserID`, `WithSessionID`, `WithMetadata` and `WithMetadataMap`:
//!   builder setters.
//! - `SetLogContext`, `GetLogContext` and `ClearLogContext`: store, clone and
//!   clear the thread-local context; `SetLogContext` logs and ignores an
//!   invalid context.
//! - Refuses an empty `RequestID`, `TraceID` or `Operation`: `Validate` returns
//!   `AirError::Internal` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The context is thread-local and is not propagated across tasks or threads.
//! - `Validate` does not check `SpanID`, user/session ids or metadata.
//! - `SetLogContext` drops an invalid context after logging the error; it
//!   returns no error to the caller.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use uuid::Uuid;

use crate::{Result, Utility::GenerateRequestID, dev_log};

/// Context for structured logging with request, trace and span ids and
/// optional user, session and metadata fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogContext {

	/// Request correlation id (serde key `RequestId`).
	#[serde(rename = "RequestId")]
	pub RequestID:String,

	/// Trace correlation id (serde key `TraceId`).
	#[serde(rename = "TraceId")]
	pub TraceID:String,

	/// Span id (serde key `SpanID`).
	#[serde(rename = "SpanID")]
	pub SpanID:String,

	/// Optional user id (serde key `UserId`).
	#[serde(rename = "UserId")]
	pub UserID:Option<String>,

	/// Optional session id (serde key `SessionId`).
	#[serde(rename = "SessionId")]
	pub SessionID:Option<String>,

	/// Operation name logged with every message.
	pub Operation:String,

	/// Extra key-value metadata.
	pub Metadata:HashMap<String, String>,
}

impl LogContext {

	/// Create a context with generated UUID v4 request, trace and span ids,
	/// empty metadata and no user or session id.
	pub fn New(Operation:impl Into<String>) -> Self {
		let RequestID = crate::Utility::GenerateRequestID();

		let TraceID = crate::Utility::GenerateRequestID();

		let SpanID = uuid::Uuid::new_v4().to_string();

		Self {
			Metadata:HashMap::new(),

			Operation:Operation.into(),

			RequestID,

			SessionID:None,

			SpanID,

			TraceID,

			UserID:None,
		}
	}

	/// Require non-empty `RequestID`, `TraceID` and `Operation`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` for the first empty required field.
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

	/// Set `UserID`.
	pub fn WithUserID(mut self, UserID:String) -> Self {
		self.UserID = Some(UserID);

		self
	}

	/// Set `SessionID`.
	pub fn WithSessionID(mut self, SessionID:String) -> Self {
		self.SessionID = Some(SessionID);

		self
	}

	/// Insert one metadata entry, replacing an existing key.
	pub fn WithMetadata(mut self, Key:String, Value:String) -> Self {
		self.Metadata.insert(Key, Value);

		self
	}

	/// Extend metadata with all entries from `Metadata`.
	pub fn WithMetadataMap(mut self, Metadata:HashMap<String, String>) -> Self {
		self.Metadata.extend(Metadata);

		self
	}
}

thread_local! {

	/// Current thread's log context, if any.
	static Current: std::cell::RefCell<Option<LogContext>> = std::cell::RefCell::new(None);
}

/// Validate and store `Context` as the current thread's log context; log an
/// error and leave the context unchanged when validation fails.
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

	Current.with(|ctx| {
		*ctx.borrow_mut() = Some(Context);
	});
}

/// Clone and return the current thread's log context, if set.
pub fn GetLogContext() -> Option<LogContext> {

	Current.with(|Context| Context.borrow().clone())
}

/// Clear the current thread's log context.
pub fn ClearLogContext() {

	Current.with(|Context| {
		*Context.borrow_mut() = None;
	});
}
