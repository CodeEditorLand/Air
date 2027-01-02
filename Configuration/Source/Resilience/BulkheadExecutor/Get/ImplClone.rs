//! # LibraryAir::Resilience::BulkheadExecutor::Get::ImplClone: clone shares the semaphore and atomic counters with the original

impl Clone for ResilienceBulkheadExecutor {
	/// Clone shares the semaphore and atomic counters with the original.
	fn clone(&self) -> Self {
		Self {
			config: self.config.clone(),

			current_requests: self.current_requests.clone(),

			name: self.name.clone(),

			queue_size: self.queue_size.clone(),

			semaphore: self.semaphore.clone(),

			total_completed: self.total_completed.clone(),

			total_rejected: self.total_rejected.clone(),

			total_timed_out: self.total_timed_out.clone(),
		}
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
