//! # LibraryAir::Resilience::BulkheadExecutor::New::Execute: run `f` under the bulkhead's queue, permit and timeout rules

impl ResilienceBulkheadExecutor {
	/// Run `f` under the bulkhead's queue, permit and timeout rules.
	///
	/// # Errors
	///
	/// Returns `Err` when `timeout_secs` is zero, the queue is full, the permit
	/// wait times out, the future times out, the semaphore fails, or `f`
	/// returns `Err`.
	pub async fn Execute<F, R>(&self, f: F) -> Result<R, String>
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

			// Acquire permit with timeout; hold it until execution finishes
			let _Permit = match tokio::time::timeout(
				Duration::from_secs(self.config.timeout_secs),
				self.semaphore.acquire(),
			)
			.await
			{
				Ok(Ok(Permit)) => {
					// Permit acquired; decrement queue size and hold the permit
					self.queue_size.fetch_sub(1, Ordering::AcqRel);

					Permit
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

			// Increment current requests; the permit stays held until this
			// async block ends.
			self.current_requests.fetch_add(1, Ordering::AcqRel);

			// Execute with timeout (no catch_unwind to avoid interior
			// mutability issues)
			let execution_result = tokio::time::timeout(
				Duration::from_secs(self.config.timeout_secs),
				f,
			)
			.await;

			let execution_result: Result<R, String> = match execution_result {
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
		BulkheadExecutor::ResilienceBulkheadExecutor,
		BulkheadStatistics::ResilienceBulkheadStatistics as BulkheadStatistics,
	},
	dev_log,
};
