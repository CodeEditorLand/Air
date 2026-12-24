use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::Result;
use crate::Utility::GenerateRequestID;
use crate::dev_log;

pub mod New;

pub mod Validate;

pub mod WithUserID;

pub mod WithSessionID;

pub mod WithMetadata;

pub mod WithMetadataMap;

/// Context for structured logging with request, trace and span ids and
/// optional user, session and metadata fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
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

thread_local! {

	/// Current thread's log context, if any.
	pub static Current: std::cell::RefCell<Option<Struct>> =
		std::cell::RefCell::new(None);
}
