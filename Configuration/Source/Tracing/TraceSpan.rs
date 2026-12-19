//! # Tracing::Struct: one span in a trace
//!
//! ## What this is
//!
//! A span's identity - its own id, its trace, its optional parent - together
//! with the operation it covers, its status and the events inside it.
//!
//! ## What it refuses
//!
//! - An orphan span: the trace id and the optional parent id travel with the
//!   span, so a span can be placed in its trace even when it is the root.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Tracing::{
	SpanEvent::Struct as SpanEvent,
	SpanStatus::Enum as SpanStatus,
};

/// A single span in a trace
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub span_id:String,

	pub trace_id:String,

	pub parent_span_id:Option<String>,

	pub operation_name:String,

	pub start_time:u64,

	pub end_time:Option<u64>,

	pub status:SpanStatus,

	pub attributes:HashMap<String, String>,

	#[serde(rename = "events")]
	pub Events:Vec<SpanEvent>,

	pub error:Option<String>,

	pub duration_ms:Option<u64>,
}
