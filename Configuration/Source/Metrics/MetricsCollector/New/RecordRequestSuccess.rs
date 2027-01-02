//! # Metrics::MetricsCollector::New::RecordRequestSuccess: record one successful request: increment `requests_total` and `requests_successful`, add the latency counters and update min/max latency

impl MetricsMetricsCollector {
	/// Record one successful request: add 1 to `requests_total` and
	/// `requests_successful`, add the latency in milliseconds to
	/// `request_latency_sum_ms` and `request_latency_count`, and update the
	/// min/max latency.
	pub fn RecordRequestSuccess(&self, LatencySeconds: f64) {
		let _ = self.ValidateAggregation();

		let LatencyMs = (LatencySeconds * 1000.0) as u64;

		// Update request counts
		let _ = self.requests_total.fetch_add(1, Ordering::Relaxed);

		let _ = self.requests_successful.fetch_add(1, Ordering::Relaxed);

		// Update latency metrics
		let _ =
			self.request_latency_sum_ms.fetch_add(LatencyMs, Ordering::Relaxed);

		let _ = self.request_latency_count.fetch_add(1, Ordering::Relaxed);

		// Update min/max latency
		MinMaxUpdate(
			&self.request_latency_min_ms,
			&self.request_latency_max_ms,
			LatencyMs,
		);

		dev_log!(
			"metrics",
			"[Metrics] Recorded successful request with latency: {:.3}s",
			LatencySeconds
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
