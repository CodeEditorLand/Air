//! # LibraryAir::Resilience::BulkheadStatistics: bulkhead counters
//!
//! ## Contract
//!
//! - `Struct { name, current_concurrent, current_queue, max_concurrent,
//!   max_queue, total_rejected, total_completed, total_timed_out }`:
//!   serializable snapshot of `BulkheadExecutor` load and counters with field
//!   names as serde keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `BulkheadExecutor::GetStatistics`
//!   fills it.
//! - A snapshot is a point-in-time copy; it does not update as the executor
//!   runs.

/// Bulkhead statistics for metrics export.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResilienceBulkheadStatistics {
	/// Bulkhead name.
	pub name: String,

	/// Requests currently executing.
	pub current_concurrent: u32,

	/// Requests waiting for a permit.
	pub current_queue: u32,

	/// Configured concurrent limit.
	pub max_concurrent: usize,

	/// Configured queue limit.
	pub max_queue: usize,

	/// Requests rejected because the queue was full.
	pub total_rejected: u64,

	/// Requests that finished with `Ok`.
	pub total_completed: u64,

	/// Requests that timed out waiting for a permit or during execution.
	pub total_timed_out: u64,
}

use serde::{Deserialize, Serialize};
