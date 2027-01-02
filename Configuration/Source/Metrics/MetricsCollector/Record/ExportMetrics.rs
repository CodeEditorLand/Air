//! # Metrics::MetricsCollector::Record::ExportMetrics: render the exported counters as Prometheus text lines

impl MetricsMetricsCollector {
	/// Render the exported counters as Prometheus text lines.
	///
	/// Includes request, error, resource, authentication, download, indexing
	/// and update counters plus the request latency average/min/max gauges
	/// and one `air_errors_by_type_total{error_type="..."}` line per redacted
	/// error type. The minimum latency gauge is reported as `0` until a
	/// request is recorded. Always returns `Ok`.
	pub fn ExportMetrics(&self) -> Result<String> {
		let metrics_data = self.GetMetricsData();

		let mut output = Hosted::Text::Builder::TextBuilderRow::New();

		output.Line(
			"# HELP air_requests_total Total number of requests processed by \
			 Air daemon",
		);

		output.Line("# TYPE air_requests_total counter");

		output.Line(&format!(
			"air_requests_total {}",
			metrics_data.requests_total
		));

		output.Line(
			"# HELP air_requests_successful Total number of successful \
			 requests",
		);

		output.Line("# TYPE air_requests_successful counter");

		output.Line(&format!(
			"air_requests_successful {}",
			metrics_data.requests_successful
		));

		output
			.Line("# HELP air_requests_failed Total number of failed requests");

		output.Line("# TYPE air_requests_failed counter");

		output.Line(&format!(
			"air_requests_failed {}",
			metrics_data.requests_failed
		));

		output
			.Line("# HELP air_errors_total Total number of errors encountered");

		output.Line("# TYPE air_errors_total counter");

		output.Line(&format!("air_errors_total {}", metrics_data.errors_total));

		output.Line("# HELP air_memory_usage_bytes Memory usage in bytes");

		output.Line("# TYPE air_memory_usage_bytes gauge");

		output.Line(&format!(
			"air_memory_usage_bytes {}",
			metrics_data.memory_bytes
		));

		output.Line(
			"# HELP air_cpu_usage_percent CPU usage in hundredths of a percent",
		);

		output.Line("# TYPE air_cpu_usage_percent gauge");

		output.Line(&format!(
			"air_cpu_usage_percent {}",
			metrics_data.cpu_percent
		));

		output
			.Line("# HELP air_active_connections Number of active connections");

		output.Line("# TYPE air_active_connections gauge");

		output.Line(&format!(
			"air_active_connections {}",
			metrics_data.active_connections
		));

		output.Line("# HELP air_threads_active Number of active threads");

		output.Line("# TYPE air_threads_active gauge");

		output.Line(&format!(
			"air_threads_active {}",
			metrics_data.active_threads
		));

		output.Line(
			"# HELP air_authentication_operations_total Total authentication \
			 operations",
		);

		output.Line("# TYPE air_authentication_operations_total counter");

		output.Line(&format!(
			"air_authentication_operations_total {}",
			metrics_data.authentication_operations
		));

		output.Line(
			"# HELP air_authentication_failures_total Total authentication \
			 failures",
		);

		output.Line("# TYPE air_authentication_failures_total counter");

		output.Line(&format!(
			"air_authentication_failures_total {}",
			metrics_data.authentication_failures
		));

		output.Line("# HELP air_downloads_total Total downloads initiated");

		output.Line("# TYPE air_downloads_total counter");

		output.Line(&format!(
			"air_downloads_total {}",
			metrics_data.downloads_total
		));

		output.Line(
			"# HELP air_downloads_completed_total Total downloads completed \
			 successfully",
		);

		output.Line("# TYPE air_downloads_completed_total counter");

		output.Line(&format!(
			"air_downloads_completed_total {}",
			metrics_data.downloads_completed
		));

		output.Line("# HELP air_downloads_failed_total Total downloads failed");

		output.Line("# TYPE air_downloads_failed_total counter");

		output.Line(&format!(
			"air_downloads_failed_total {}",
			metrics_data.downloads_failed
		));

		output.Line("# HELP air_downloads_bytes_total Total bytes downloaded");

		output.Line("# TYPE air_downloads_bytes_total counter");

		output.Line(&format!(
			"air_downloads_bytes_total {}",
			metrics_data.downloads_bytes
		));

		output.Line(
			"# HELP air_indexing_operations_total Total indexing operations",
		);

		output.Line("# TYPE air_indexing_operations_total counter");

		output.Line(&format!(
			"air_indexing_operations_total {}",
			metrics_data.indexing_operations
		));

		output.Line("# HELP air_indexing_entries Number of indexed entries");

		output.Line("# TYPE air_indexing_entries gauge");

		output.Line(&format!(
			"air_indexing_entries {}",
			metrics_data.indexing_entries
		));

		output.Line(
			"# HELP air_updates_checked_total Total update checks performed",
		);

		output.Line("# TYPE air_updates_checked_total counter");

		output.Line(&format!(
			"air_updates_checked_total {}",
			metrics_data.updates_checked
		));

		output.Line("# HELP air_updates_applied_total Total updates applied");

		output.Line("# TYPE air_updates_applied_total counter");

		output.Line(&format!(
			"air_updates_applied_total {}",
			metrics_data.updates_applied
		));

		let LatencyMin =
			if self.request_latency_count.load(Ordering::Relaxed) == 0 {
				0
			} else {
				metrics_data.latency_min_ms
			};

		output.Line(
			"# HELP air_request_latency_avg_ms Average request latency in \
			 milliseconds",
		);

		output.Line("# TYPE air_request_latency_avg_ms gauge");

		output.Line(&format!(
			"air_request_latency_avg_ms {:.3}",
			metrics_data.latency_avg_ms
		));

		output.Line(
			"# HELP air_request_latency_min_ms Minimum request latency in \
			 milliseconds",
		);

		output.Line("# TYPE air_request_latency_min_ms gauge");

		output.Line(&format!("air_request_latency_min_ms {}", LatencyMin));

		output.Line(
			"# HELP air_request_latency_max_ms Maximum request latency in \
			 milliseconds",
		);

		output.Line("# TYPE air_request_latency_max_ms gauge");

		output.Line(&format!(
			"air_request_latency_max_ms {}",
			metrics_data.latency_max_ms
		));

		output.Line(
			"# HELP air_errors_by_type_total Total errors by redacted error \
			 type",
		);

		output.Line("# TYPE air_errors_by_type_total counter");

		let _ =
			self.errors_by_type.scan::<String, ()>(.., |ErrorType, Count| {
				output.Line(&format!(
					"air_errors_by_type_total{{error_type=\"{}\"}} {}",
					EscapeLabelValue(ErrorType),
					Count
				));

				std::ops::ControlFlow::Continue(())
			});

		Ok(output.Finish())
	}
}

/// Escape a Prometheus label value: backslash, double quote and newline.
fn EscapeLabelValue(Value: &str) -> String {
	Value.replace('\\', "\\\\").replace('\n', "\\n").replace('"', "\\\"")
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
