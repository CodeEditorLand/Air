//! # Metrics::MetricsCollector::Get::Reset: zero every counter and restore `request_latency_min_ms` to `u64::MAX`; `errors_by_type` and the aggregator are not cleared

impl MetricsMetricsCollector {
	/// Zero every counter and restore `request_latency_min_ms` to
	/// `u64::MAX`; `errors_by_type` and the aggregator are not cleared.
	#[cfg(test)]
	pub fn Reset(&self) {
		self.requests_total.store(0, Ordering::Relaxed);

		self.requests_successful.store(0, Ordering::Relaxed);

		self.requests_failed.store(0, Ordering::Relaxed);

		self.request_latency_sum_ms.store(0, Ordering::Relaxed);

		self.request_latency_count.store(0, Ordering::Relaxed);

		self.request_latency_min_ms.store(u64::MAX, Ordering::Relaxed);

		self.request_latency_max_ms.store(0, Ordering::Relaxed);

		self.errors_total.store(0, Ordering::Relaxed);

		self.memory_usage_bytes.store(0, Ordering::Relaxed);

		self.cpu_usage_percent.store(0, Ordering::Relaxed);

		self.active_connections.store(0, Ordering::Relaxed);

		self.threads_active.store(0, Ordering::Relaxed);

		self.authentication_operations.store(0, Ordering::Relaxed);

		self.authentication_failures.store(0, Ordering::Relaxed);

		self.downloads_total.store(0, Ordering::Relaxed);

		self.downloads_completed.store(0, Ordering::Relaxed);

		self.downloads_failed.store(0, Ordering::Relaxed);

		self.downloads_bytes_total.store(0, Ordering::Relaxed);

		self.indexing_operations.store(0, Ordering::Relaxed);

		self.indexing_entries.store(0, Ordering::Relaxed);

		self.updates_checked.store(0, Ordering::Relaxed);

		self.updates_applied.store(0, Ordering::Relaxed);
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
