//! # LibraryAir::Metrics::Test: metrics unit tests
//!
//! ## Contract
//!
//! - Proves: `ExportMetrics` renders the request latency average/min/max gauges
//!   and one `air_errors_by_type_total{error_type="..."}` line per redacted
//!   error type, never leaks a sensitive error type, and reports the minimum
//!   latency as `0` when no request has been recorded.
//! - Refuses: nothing at this level; assertions fail the test run.
//!
//! ## Limits
//!
//! - Each test builds its own collector; the process-wide `GetMetrics`
//!   singleton is not touched.

#[cfg(test)]
mod Test {
	/// Assertion: latency gauges and the per-error-type breakdown are exported
	/// with redacted labels, and an empty collector reports a zero minimum.
	#[test]
	fn export_metrics_includes_latency_and_error_breakdown() {
		let collector = MetricsCollector::new().expect("create collector");

		collector.RecordRequestSuccess(0.25);

		collector.RecordRequestFailure("timeout", 0.75);

		collector.RecordRequestFailure("password=hunter2", 0.5);

		let text = collector.ExportMetrics().expect("export metrics");

		assert!(text.contains("air_request_latency_avg_ms 500.000"), "{text}");

		assert!(text.contains("air_request_latency_min_ms 250"), "{text}");

		assert!(text.contains("air_request_latency_max_ms 750"), "{text}");

		assert!(
			text.contains("air_errors_by_type_total{error_type=\"timeout\"} 1"),

			"{text}"
		);

		assert!(
			text.contains(
				"air_errors_by_type_total{error_type=\"sensitive_error\"} 1"
			),

			"{text}"
		);

		assert!(!text.contains("hunter2"), "{text}");

		let empty = MetricsCollector::new().expect("create collector");

		let text = empty.ExportMetrics().expect("export metrics");

		assert!(text.contains("air_request_latency_min_ms 0"), "{text}");

		assert!(!text.contains(&u64::MAX.to_string()), "{text}");
	}

	use crate::Metrics::MetricsCollector::MetricsMetricsCollector as MetricsCollector;
}
