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
	/// Return `(current_requests, queue_size)`.
	pub async fn GetLoad(&self) -> (u32, u32) {
		(
			self.current_requests.load(Ordering::Acquire),
			self.queue_size.load(Ordering::Acquire),
		)
	}
}
