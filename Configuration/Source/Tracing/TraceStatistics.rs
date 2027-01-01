//! # Tracing::TraceStatistics: the trace tally
//!
//! ## Contract
//!
//! - `TracingTraceStatistics`: serializable tally of `total_traces`,
//!   `total_spans`, `completed_spans`, `failed_spans` and `in_progress_spans`.
//! - `MUST` report the per-state counts beside the total they came from so a
//!   reader can compare parts against the whole (mechanism: fields on one
//!   record).
//!
//! ## Limits
//!
//! - The counts do not necessarily sum: `TraceGenerator::GetStatistics` counts
//!   `Cancelled` spans only in `total_spans`, not in any per-state bucket.
//! - Does not track spans that were removed by `CleanupOldSpans`.

/// Trace statistics for monitoring.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingTraceStatistics {
	/// Number of distinct traces observed.
	pub total_traces: u64,

	/// Total spans recorded across all traces.
	pub total_spans: u64,

	/// Spans with status `Completed`.
	pub completed_spans: u64,

	/// Spans with status `Failed`.
	pub failed_spans: u64,

	/// Spans with status `Started` or `Active`.
	pub in_progress_spans: u64,
}

use serde::{Deserialize, Serialize};
