//! # LibraryAir::Logging::LogContext::LogContext: context for structured logging with request, trace and span ids and optional user, session and metadata fields

pub mod New;

pub mod Validate;

pub mod WithUserID;

pub mod WithSessionID;

pub mod WithMetadata;

pub mod WithMetadataMap;

/// Context for structured logging with request, trace and span ids and
/// optional user, session and metadata fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogContextLogContext {
	/// Request correlation id (serde key `RequestID`).
	#[serde(rename = "RequestID")]
	pub RequestID: String,

	/// Trace correlation id (serde key `TraceID`).
	#[serde(rename = "TraceID")]
	pub TraceID: String,

	/// Span id (serde key `SpanID`).
	#[serde(rename = "SpanID")]
	pub SpanID: String,

	/// Optional user id (serde key `UserID`).
	#[serde(rename = "UserID")]
	pub UserID: Option<String>,

	/// Optional session id (serde key `SessionID`).
	#[serde(rename = "SessionID")]
	pub SessionID: Option<String>,

	/// Operation name logged with every message.
	pub Operation: String,

	/// Extra key-value metadata.
	pub Metadata: BBTreeMap<String, String>,
}

thread_local! {

	/// Current thread's log context, if any.
	pub static Current: std::cell::RefCell<Option<LogContextLogContext>> =
		std::cell::RefCell::new(None);
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::{Result, Utility::GenerateRequestID, dev_log};
