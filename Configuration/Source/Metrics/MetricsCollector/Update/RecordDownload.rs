impl Struct {
	/// Increment `downloads_total`, add `Bytes` to `downloads_bytes_total`,
	/// and increment `downloads_completed` or `downloads_failed`.
	pub fn RecordDownload(&self, Success:bool, Bytes:u64) {
		let _ = self.downloads_total.fetch_add(1, Ordering::Relaxed);

		let _ = self.downloads_bytes_total.fetch_add(Bytes, Ordering::Relaxed);

		if Success {
			let _ = self.downloads_completed.fetch_add(1, Ordering::Relaxed);
		} else {
			let _ = self.downloads_failed.fetch_add(1, Ordering::Relaxed);
		}
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicI64, AtomicU64, Ordering},
};
use crate::AirError;
use crate::Metrics::AggregationValidator::Struct as AggregationValidator;
use crate::Metrics::MinMaxUpdate::MinMaxUpdate;
use crate::Result;
use crate::dev_log;
use crate::Metrics::MetricsCollector::Struct;
