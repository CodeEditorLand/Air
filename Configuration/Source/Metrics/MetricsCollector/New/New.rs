//! # Metrics::MetricsCollector::New::New: create a collector with every counter at zero, `request_latency_min_ms` at `u64::MAX` and a 3600-second aggregation window; logs that it is ready

impl MetricsMetricsCollector {
	/// Create a collector with every counter at zero, `request_latency_min_ms`
	/// at `u64::MAX` and a 3600-second aggregation window; logs that it is
	/// ready.
	///
	/// Always returns `Ok`; the `Result` is part of the constructor signature.
	pub fn new() -> Result<Self> {
		dev_log!(
			"metrics",
			"[Metrics] MetricsCollector initialized successfully"
		);

		Ok(Self {
			active_connections: Arc::new(AtomicU64::new(0)),
			aggregator: Arc::new(std::sync::Mutex::new(
				AggregationValidator::new(3600),
			)),
			authentication_failures: Arc::new(AtomicU64::new(0)),
			authentication_operations: Arc::new(AtomicU64::new(0)),
			cpu_usage_percent: Arc::new(AtomicU64::new(0)),
			downloads_bytes_total: Arc::new(AtomicU64::new(0)),
			downloads_completed: Arc::new(AtomicU64::new(0)),
			downloads_failed: Arc::new(AtomicU64::new(0)),
			downloads_total: Arc::new(AtomicU64::new(0)),
			errors_by_type: Arc::new(bbtree::BBTreeMap::new()),
			errors_total: Arc::new(AtomicU64::new(0)),
			indexing_entries: Arc::new(AtomicI64::new(0)),
			indexing_operations: Arc::new(AtomicU64::new(0)),
			memory_usage_bytes: Arc::new(AtomicI64::new(0)),
			request_latency_count: Arc::new(AtomicU64::new(0)),
			request_latency_max_ms: Arc::new(AtomicU64::new(0)),
			request_latency_min_ms: Arc::new(AtomicU64::new(u64::MAX)),
			request_latency_sum_ms: Arc::new(AtomicU64::new(0)),
			requests_failed: Arc::new(AtomicU64::new(0)),
			requests_successful: Arc::new(AtomicU64::new(0)),
			requests_total: Arc::new(AtomicU64::new(0)),
			threads_active: Arc::new(AtomicU64::new(0)),
			updates_applied: Arc::new(AtomicU64::new(0)),
			updates_checked: Arc::new(AtomicU64::new(0)),
		})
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
