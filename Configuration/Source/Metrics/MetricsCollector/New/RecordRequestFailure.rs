//! # Metrics::MetricsCollector::New::RecordRequestFailure: record one failed request: increment `requests_total`, `requests_failed` and `errors_total`, add and update latency counters, and increment `errors_by_type`

impl MetricsMetricsCollector {
	/// Record one failed request: add 1 to `requests_total`,
	/// `requests_failed` and `errors_total`, add the latency in milliseconds
	/// to the latency counters, update min/max latency, and increment
	/// `errors_by_type` under the redacted `ErrorType`.
	pub fn RecordRequestFailure(&self, ErrorType: &str, LatencySeconds: f64) {
		let _ = self.ValidateAggregation();

		let LatencyMs = (LatencySeconds * 1000.0) as u64;

		// Update request counts
		let _ = self.requests_total.fetch_add(1, Ordering::Relaxed);

		let _ = self.requests_failed.fetch_add(1, Ordering::Relaxed);

		let _ = self.errors_total.fetch_add(1, Ordering::Relaxed);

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

		// Track error by type with redaction
		let RedactedError = self.RedactErrorType(ErrorType);

		let RedactedErrorClone = RedactedError.clone();

		let _ = self.errors_by_type.update_or_insert(
			RedactedError,
			1,
			|_, Count, Delta| *Count += Delta,
		);

		dev_log!(
			"metrics",
			"[Metrics] Recorded failed request: {}, latency: {:.3}s",
			RedactedErrorClone,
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
