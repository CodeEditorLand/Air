//! # Tracing::TraceStatistics: the trace tally
//!
//! ## What this is
//!
//! How many traces and spans have run, and how the spans split across
//! completed, failed and in progress.
//!
//! ## What it refuses
//!
//! - A count that does not add up: the per-state span counts are reported
//!   beside the total they came from, so a reader can check the parts against
//!   the whole.

use serde::{Deserialize, Serialize};

/// Trace statistics for monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceStatistics {
	pub total_traces:u64,

	pub total_spans:u64,

	pub completed_spans:u64,

	pub failed_spans:u64,

	pub in_progress_spans:u64,
}
