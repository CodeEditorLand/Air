//! # LibraryAir::Resilience::BulkheadExecutor: concurrency limiter
//!
//! ## Contract
//!
//! - `new(<Name>, <Config>) -> Self`: creates a semaphore with `max_concurrent`
//!   permits and zeroed counters.
//! - `ValidateConfig(&BulkheadConfig) -> Result<(), String>`: refuses
//!   `max_concurrent == 0`, `max_queue == 0` or `timeout_secs == 0` (mechanism:
//!   `Result`).
//! - `Execute(<Future>) -> Result<R, String>`: refuses when the queue is at
//!   `max_queue` (`Bulkhead queue full`), when `timeout_secs` is zero, when the
//!   permit wait or the future exceeds `timeout_secs`, and propagates the
//!   future's `Err` (mechanism: `Result`).
//! - `GetLoad() -> (u32, u32)`: current concurrent and queued counts.
//! - `GetStatistics() -> BulkheadStatistics`: snapshot of current load, limits
//!   and the rejected/completed/timed-out counters.
//! - `GetUtilization() -> f64`: current concurrent count as a percentage of
//!   `max_concurrent`, or `0.0` when `max_concurrent == 0`.
//!
//! ## Limits
//!
//! - No panic recovery: `Execute` has no `catch_unwind`.
//! - `timeout_secs` bounds both the permit wait and the future; a future that
//!   consumes most of it leaves no separate budget.

#[path = "BulkheadExecutor/New.rs"]
pub mod New;

#[path = "BulkheadExecutor/Get.rs"]
pub mod Get;

/// Bulkhead semaphore for resource isolation with metrics.
#[derive(Debug)]
pub struct ResilienceBulkheadExecutor {
	/// Bulkhead name used in logs and statistics.
	name: String,

	/// Semaphore bounding concurrent permits.
	semaphore: Arc<tokio::sync::Semaphore>,

	/// Configured limits.
	config: BulkheadConfig,

	/// Requests currently executing.
	current_requests: Arc<AtomicU32>,

	/// Requests waiting for a permit.
	queue_size: Arc<AtomicU32>,

	/// Requests rejected because the queue was full.
	total_rejected: Arc<AtomicU64>,

	/// Requests that finished with `Ok`.
	total_completed: Arc<AtomicU64>,

	/// Requests that timed out waiting for a permit or during execution.
	total_timed_out: Arc<AtomicU64>,
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, AtomicU64, Ordering},
	},
	time::Duration,
};

use crate::{
	Resilience::{
		BulkheadConfig::BulkheadConfiguration as BulkheadConfig,
		BulkheadStatistics::ResilienceBulkheadStatistics as BulkheadStatistics,
	},
	dev_log,
};
