//! # LibraryAir::Resilience::BulkheadExecutor::New::New: create a bulkhead with a semaphore sized to `config.max_concurrent` and zeroed counters

impl ResilienceBulkheadExecutor {
	/// Create a bulkhead with a semaphore sized to `config.max_concurrent` and
	/// zeroed counters.
	pub fn new(name: String, config: BulkheadConfig) -> Self {
		let Max = config.max_concurrent;

		Self {
			config,

			current_requests: Arc::new(AtomicU32::new(0)),

			name: name.clone(),

			queue_size: Arc::new(AtomicU32::new(0)),

			semaphore: Arc::new(tokio::sync::Semaphore::new(Max)),

			total_completed: Arc::new(AtomicU64::new(0)),

			total_rejected: Arc::new(AtomicU64::new(0)),

			total_timed_out: Arc::new(AtomicU64::new(0)),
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
