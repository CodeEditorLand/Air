use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, AtomicU64, Ordering},
	},
	time::Duration,
};
use crate::dev_log;
use crate::Resilience::BulkheadConfig::Struct as BulkheadConfig;
use crate::Resilience::BulkheadStatistics::Struct as BulkheadStatistics;
use crate::Resilience::BulkheadExecutor::Struct;

impl Struct {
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
}
