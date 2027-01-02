//! # Metrics::MetricsCollector::Update::UpdateResourceMetrics: store memory in bytes, CPU in hundredths of a percent, active connections and active threads

impl MetricsMetricsCollector {
	/// Store memory in bytes, CPU in hundredths of a percent, active
	/// connections and active threads.
	pub fn UpdateResourceMetrics(
		&self,

		MemoryBytes: u64,

		CPUPercent: f64,

		ActiveConns: u64,

		ActiveThreads: u64,
	) {
		self.memory_usage_bytes.store(MemoryBytes as i64, Ordering::Relaxed);

		self.cpu_usage_percent
			.store((CPUPercent * 100.0) as u64, Ordering::Relaxed);

		self.active_connections.store(ActiveConns, Ordering::Relaxed);

		self.threads_active.store(ActiveThreads, Ordering::Relaxed);

		dev_log!(
			"metrics",
			"[Metrics] Updated resource metrics - Memory: {}B, CPU: {:.1}%, \
			 Connections: {}, Threads: {}",
			MemoryBytes,
			CPUPercent,
			ActiveConns,
			ActiveThreads
		);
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
