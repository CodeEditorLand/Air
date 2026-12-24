impl Clone for Struct {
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
