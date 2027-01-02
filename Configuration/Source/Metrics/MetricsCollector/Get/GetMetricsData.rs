//! # Metrics::MetricsCollector::Get::GetMetricsData: snapshot the counters into a `MetricsData` with `timestamp` from `Utility::CurrentTimestamp`

impl MetricsMetricsCollector {
	/// Snapshot the counters into a `MetricsData` with `timestamp` from
	/// `Utility::CurrentTimestamp`.
	pub fn GetMetricsData(
		&self,
	) -> crate::Metrics::MetricsData::MetricsMetricsData {
		let latency_avg =
			if self.request_latency_count.load(Ordering::Relaxed) > 0 {
				self.request_latency_sum_ms.load(Ordering::Relaxed) as f64
					/ self.request_latency_count.load(Ordering::Relaxed) as f64
			} else {
				0.0
			};

		crate::Metrics::MetricsData::MetricsMetricsData {
			active_connections: self.active_connections.load(Ordering::Relaxed),

			active_threads: self.threads_active.load(Ordering::Relaxed),

			authentication_failures: self
				.authentication_failures
				.load(Ordering::Relaxed),

			authentication_operations: self
				.authentication_operations
				.load(Ordering::Relaxed),

			cpu_percent: self.cpu_usage_percent.load(Ordering::Relaxed) as f64
				/ 100.0,

			downloads_bytes: self.downloads_bytes_total.load(Ordering::Relaxed),

			downloads_completed: self
				.downloads_completed
				.load(Ordering::Relaxed),

			downloads_failed: self.downloads_failed.load(Ordering::Relaxed),

			downloads_total: self.downloads_total.load(Ordering::Relaxed),

			errors_total: self.errors_total.load(Ordering::Relaxed),

			indexing_entries: self
				.indexing_entries
				.load(Ordering::Relaxed)
				.max(0) as u64,

			indexing_operations: self
				.indexing_operations
				.load(Ordering::Relaxed),

			latency_avg_ms: latency_avg,

			latency_max_ms: self.request_latency_max_ms.load(Ordering::Relaxed),

			latency_min_ms: self.request_latency_min_ms.load(Ordering::Relaxed),

			memory_bytes: self.memory_usage_bytes.load(Ordering::Relaxed).max(0)
				as u64,

			requests_failed: self.requests_failed.load(Ordering::Relaxed),

			requests_successful: self
				.requests_successful
				.load(Ordering::Relaxed),

			requests_total: self.requests_total.load(Ordering::Relaxed),

			timestamp: crate::Utility::CurrentTimestamp(),

			updates_applied: self.updates_applied.load(Ordering::Relaxed),

			updates_checked: self.updates_checked.load(Ordering::Relaxed),
		}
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
