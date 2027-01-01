//! # Tracing::TraceMetadata: the identity of a trace
//!
//! ## Contract
//!
//! - `TracingTraceMetadata`: serializable trace summary holding `trace_id`,
//!   `root_span_id`, `total_spans`, `root_operation`, `start_time`, `end_time`,
//!   `total_duration_ms` and `status`.
//! - `MUST` carry both `trace_id` and `root_span_id`, so a trace can be joined
//!   across processes rather than inferred from timing (mechanism: non-optional
//!   `String` fields).
//!
//! ## Limits
//!
//! - Does not validate that ids are non-empty or that `end_time` follows
//!   `start_time`; `TraceGenerator::GetTraceMetadata` derives the values.

/// Distributed trace metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingTraceMetadata {
	/// Trace identifier.
	pub trace_id: String,

	/// Span identifier of the trace's root span.
	pub root_span_id: String,

	/// Number of spans recorded for the trace.
	pub total_spans: usize,

	/// Operation name of the root span.
	pub root_operation: String,

	/// Root span start time in milliseconds since the UNIX epoch.
	pub start_time: u64,

	/// Latest span end time in milliseconds since the UNIX epoch.
	pub end_time: Option<u64>,

	/// Maximum single-span duration in milliseconds.
	pub total_duration_ms: Option<u64>,

	/// Aggregate trace status derived from its spans.
	pub status: TraceStatus,
}

use serde::{Deserialize, Serialize};

use crate::Tracing::TraceStatus::TracingTraceStatus as TraceStatus;
