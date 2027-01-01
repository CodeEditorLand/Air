//! # Tracing::TraceSpan: one span in a trace
//!
//! ## Contract
//!
//! - `TracingTraceSpan`: serializable span holding its own `span_id`,
//!   `trace_id`, optional `parent_span_id`, `operation_name`, timing, `status`,
//!   `attributes`, `Events` (serialized as `events`), `error` and
//!   `duration_ms`.
//! - `MUST` keep `parent_span_id` optional so a root span (`None`) is
//!   distinguishable from a child (mechanism: `Option<String>`).
//!
//! ## Limits
//!
//! - Does not validate that `span_id` or `trace_id` is non-empty, nor that
//!   `duration_ms` matches `end_time - start_time`.
//! - Does not enforce legal status transitions.

/// A single span in a trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingTraceSpan {
	/// Span identifier.
	pub span_id: String,

	/// Trace identifier this span belongs to.
	pub trace_id: String,

	/// Parent span identifier, or `None` for a root span.
	pub parent_span_id: Option<String>,

	/// Operation name covered by the span.
	pub operation_name: String,

	/// Start time in milliseconds since the UNIX epoch.
	pub start_time: u64,

	/// End time in milliseconds since the UNIX epoch.
	pub end_time: Option<u64>,

	/// Current span status.
	pub status: SpanStatus,

	/// Key-value attributes attached to the span.
	pub attributes: BBTreeMap<String, String>,

	/// Events recorded inside the span.
	#[serde(rename = "events")]
	pub Events: Vec<SpanEvent>,

	/// Sanitized error message when the span failed.
	pub error: Option<String>,

	/// Duration in milliseconds, set when the span completes.
	pub duration_ms: Option<u64>,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::Tracing::{
	SpanEvent::TracingSpanEvent as SpanEvent,
	SpanStatus::TracingSpanStatus as SpanStatus,
};
