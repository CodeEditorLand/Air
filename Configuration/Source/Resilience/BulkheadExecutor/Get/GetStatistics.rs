//! # LibraryAir::Resilience::BulkheadExecutor::Get::GetStatistics: return a snapshot of current load, limits and counters

impl ResilienceBulkheadExecutor {
	/// Return a snapshot of current load, limits and counters.
	pub async fn GetStatistics(&self) -> BulkheadStatistics {
		BulkheadStatistics {
			current_concurrent: self.current_requests.load(Ordering::Acquire),

			current_queue: self.queue_size.load(Ordering::Acquire),

			max_concurrent: self.config.max_concurrent,

			max_queue: self.config.max_queue,

			name: self.name.clone(),

			total_completed: self.total_completed.load(Ordering::Relaxed),

			total_rejected: self.total_rejected.load(Ordering::Relaxed),

			total_timed_out: self.total_timed_out.load(Ordering::Relaxed),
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
