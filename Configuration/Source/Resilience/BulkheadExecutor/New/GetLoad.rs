//! # LibraryAir::Resilience::BulkheadExecutor::New::GetLoad: return `(current_requests, queue_size)`

impl ResilienceBulkheadExecutor {
	/// Return `(current_requests, queue_size)`.
	pub async fn GetLoad(&self) -> (u32, u32) {
		(
			self.current_requests.load(Ordering::Acquire),
			self.queue_size.load(Ordering::Acquire),
		)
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
