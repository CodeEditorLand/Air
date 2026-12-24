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
