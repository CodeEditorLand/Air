//! # Air::Resilience::BulkheadExecutor: concurrency limiter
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
//! - The `SemaphorePermit` is bound to `_` inside the `match`, so it is dropped
//!   when the arm ends; `max_concurrent` is not enforced across concurrent
//!   calls.
//! - On the permit-acquired path `queue_size` is decremented twice (inside the
//!   `Ok(Ok(_))` arm and after the `match`), which can underflow the counter.
//! - No panic recovery: `Execute` has no `catch_unwind`.
//! - `timeout_secs` bounds both the permit wait and the future; a future that
//!   consumes most of it leaves no separate budget.

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, AtomicU64, Ordering},
	},
	time::Duration,
};

use crate::dev_log;
use super::{
	BulkheadConfig::BulkheadConfig,
	BulkheadStatistics::Struct as BulkheadStatistics,
};

/// Bulkhead semaphore for resource isolation with metrics.
#[derive(Debug)]
pub struct BulkheadExecutor {
	/// Bulkhead name used in logs and statistics.
	name:String,

	/// Semaphore bounding concurrent permits.
	semaphore:Arc<tokio::sync::Semaphore>,

	/// Configured limits.
	config:BulkheadConfig,

	/// Requests currently executing.
	current_requests:Arc<AtomicU32>,

	/// Requests waiting for a permit.
	queue_size:Arc<AtomicU32>,

	/// Requests rejected because the queue was full.
	total_rejected:Arc<AtomicU64>,

	/// Requests that finished with `Ok`.
	total_completed:Arc<AtomicU64>,

	/// Requests that timed out waiting for a permit or during execution.
	total_timed_out:Arc<AtomicU64>,
}

impl BulkheadExecutor {
	/// Create a bulkhead with a semaphore sized to `config.max_concurrent` and
	/// zeroed counters.
	pub fn new(name:String, config:BulkheadConfig) -> Self {
		let Max = config.max_concurrent;

		Self {
			config,

			current_requests:Arc::new(AtomicU32::new(0)),

			name:name.clone(),

			queue_size:Arc::new(AtomicU32::new(0)),

			semaphore:Arc::new(tokio::sync::Semaphore::new(Max)),

			total_completed:Arc::new(AtomicU64::new(0)),

			total_rejected:Arc::new(AtomicU64::new(0)),

			total_timed_out:Arc::new(AtomicU64::new(0)),
		}
	}

	/// Validate that `max_concurrent`, `max_queue` and `timeout_secs` are all
	/// greater than zero.
	///
	/// # Errors
	///
	/// Returns a message naming the first zero field.
	pub fn ValidateConfig(config:&BulkheadConfig) -> Result<(), String> {
		if config.max_concurrent == 0 {
			return Err("max_concurrent must be greater than 0".to_string());
		}

		if config.max_queue == 0 {
			return Err("max_queue must be greater than 0".to_string());
		}

		if config.timeout_secs == 0 {
			return Err("timeout_secs must be greater than 0".to_string());
		}

		Ok(())
	}

	/// Run `f` under the bulkhead's queue, permit and timeout rules.
	///
	/// # Errors
	///
	/// Returns `Err` when `timeout_secs` is zero, the queue is full, the permit
	/// wait times out, the future times out, the semaphore fails, or `f`
	/// returns `Err`.
	pub async fn Execute<F, R>(&self, f:F) -> Result<R, String>
	where
		F: std::future::Future<Output = Result<R, String>>, {
		async {
			// Validate timeout
			if self.config.timeout_secs == 0 {
				return Err(
					"Bulkhead timeout must be greater than 0".to_string()
				);
			}

			// Check queue size
			let queue = self.queue_size.load(Ordering::Acquire);

			if queue >= self.config.max_queue as u32 {
				self.total_rejected.fetch_add(1, Ordering::Relaxed);

				dev_log!(
					"resilience",
					"warn: [Bulkhead] Queue full for {}, rejecting request",
					self.name
				);

				return Err("Bulkhead queue full".to_string());
			}

			// Increment queue size
			self.queue_size.fetch_add(1, Ordering::AcqRel);

			// Acquire permit with timeout
			let _Permit = match tokio::time::timeout(
				Duration::from_secs(self.config.timeout_secs),
				self.semaphore.acquire(),
			)
			.await
			{
				Ok(Ok(_)) => {
					// Permit acquired, proceed with execution
					// Decrement queue size
					self.queue_size.fetch_sub(1, Ordering::AcqRel);
				},

				Ok(Err(e)) => {
					self.queue_size.fetch_sub(1, Ordering::AcqRel);

					return Err(format!("Bulkhead semaphore error: {}", e));
				},

				Err(_) => {
					self.queue_size.fetch_sub(1, Ordering::AcqRel);

					self.total_timed_out.fetch_add(1, Ordering::Relaxed);

					dev_log!(
						"resilience",
						"warn: [Bulkhead] Timeout waiting for permit for {}",
						self.name
					);

					return Err(
						"Bulkhead timeout waiting for permit".to_string()
					);
				},
			};

			// Decrement queue size, increment current requests
			self.queue_size.fetch_sub(1, Ordering::AcqRel);

			self.current_requests.fetch_add(1, Ordering::AcqRel);

			// Execute with timeout (no catch_unwind to avoid interior
			// mutability issues)
			let execution_result = tokio::time::timeout(
				Duration::from_secs(self.config.timeout_secs),
				f,
			)
			.await;

			let execution_result:Result<R, String> = match execution_result {
				Ok(Ok(value)) => Ok(value),

				Ok(Err(e)) => Err(e),

				Err(_) => {
					self.total_timed_out.fetch_add(1, Ordering::Relaxed);

					Err("Bulkhead execution timeout".to_string())
				},
			};

			if execution_result.is_ok() {
				self.total_completed.fetch_add(1, Ordering::Relaxed);
			}

			self.current_requests.fetch_sub(1, Ordering::AcqRel);

			execution_result
		}
		.await
	}

	/// Return `(current_requests, queue_size)`.
	pub async fn GetLoad(&self) -> (u32, u32) {
		(
			self.current_requests.load(Ordering::Acquire),
			self.queue_size.load(Ordering::Acquire),
		)
	}

	/// Return a snapshot of current load, limits and counters.
	pub async fn GetStatistics(&self) -> BulkheadStatistics {
		BulkheadStatistics {
			current_concurrent:self.current_requests.load(Ordering::Acquire),

			current_queue:self.queue_size.load(Ordering::Acquire),

			max_concurrent:self.config.max_concurrent,

			max_queue:self.config.max_queue,

			name:self.name.clone(),

			total_completed:self.total_completed.load(Ordering::Relaxed),

			total_rejected:self.total_rejected.load(Ordering::Relaxed),

			total_timed_out:self.total_timed_out.load(Ordering::Relaxed),
		}
	}

	/// Return current concurrent requests as a percentage of `max_concurrent`,
	/// or `0.0` when `max_concurrent` is zero.
	pub async fn GetUtilization(&self) -> f64 {
		let (current, _) = self.GetLoad().await;

		if self.config.max_concurrent == 0 {
			return 0.0;
		}

		(current as f64 / self.config.max_concurrent as f64) * 100.0
	}
}

impl Clone for BulkheadExecutor {
	/// Clone shares the semaphore and atomic counters with the original.
	fn clone(&self) -> Self {
		Self {
			config:self.config.clone(),

			current_requests:self.current_requests.clone(),

			name:self.name.clone(),

			queue_size:self.queue_size.clone(),

			semaphore:self.semaphore.clone(),

			total_completed:self.total_completed.clone(),

			total_rejected:self.total_rejected.clone(),

			total_timed_out:self.total_timed_out.clone(),
		}
	}
}
