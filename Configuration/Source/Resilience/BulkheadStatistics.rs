//! # Air::Resilience::BulkheadStatistics: bulkhead counters
//!
//! ## What this is
//!
//! The serializable snapshot of `BulkheadExecutor` load and counters:
//! concurrent/queued counts, limits, and rejected/completed/timed-out totals.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the executor
//!   owns updating it.

use serde::{Deserialize, Serialize};

/// Bulkhead statistics for metrics export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub name:String,

	pub current_concurrent:u32,

	pub current_queue:u32,

	pub max_concurrent:usize,

	pub max_queue:usize,

	pub total_rejected:u64,

	pub total_completed:u64,

	pub total_timed_out:u64,
}
