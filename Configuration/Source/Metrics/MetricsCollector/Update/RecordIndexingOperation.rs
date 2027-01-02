//! # Metrics::MetricsCollector::Update::RecordIndexingOperation: increment `indexing_operations` and replace `indexing_entries` with `EntriesIndexed`

impl MetricsMetricsCollector {
	/// Increment `indexing_operations` and replace `indexing_entries` with
	/// `EntriesIndexed`.
	pub fn RecordIndexingOperation(&self, EntriesIndexed: u64) {
		let _ = self.indexing_operations.fetch_add(1, Ordering::Relaxed);

		self.indexing_entries.store(EntriesIndexed as i64, Ordering::Relaxed);
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicI64, AtomicU64, Ordering},
};

use crate::{
	AirError,
	Metrics::{
		AggregationValidator::MetricsAggregationValidator as AggregationValidator,
		MetricsCollector::MetricsMetricsCollector,
		MinMaxUpdate::MinMaxUpdate,
	},
	Result,
	dev_log,
};
