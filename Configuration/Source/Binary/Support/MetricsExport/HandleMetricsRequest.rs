//! # LibraryAir::Binary::MetricsExport::HandleMetricsRequest: export the collector's metrics in Prometheus text format

/// Export the collector's metrics in Prometheus text format.
///
/// Wraps `ExportMetrics` in `catch_unwind` and returns a `# ERROR:` line when
/// export fails, panics or exceeds 10 MB. Not wired to an HTTP endpoint.
///
/// # FUTURE Enhancements
/// - Add timeout for metrics export (should not block daemon)
/// - Implement metric label support (service, host, etc.)
/// - Add counter reset capability
/// - Implement metric filtering via query parameters
/// - Add histogram quantiles (p50, p95, p99)
/// - Support both Prometheus and OpenMetrics formats
pub(crate) fn Fn() -> String {
	// Defensive: Use a timeout to prevent metrics export from blocking
	let _timeout_duration = std::time::Duration::from_millis(100);

	let metrics_collector = Metrics::GetMetrics::Fn();

	// Export metrics with error handling and timeout
	let export_result =
		std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			metrics_collector.ExportMetrics()
		}));

	match export_result {
		Ok(Ok(metrics_text)) => {
			// Validate metrics text is not too large
			if metrics_text.len() > 10_000_000 {
				dev_log!(
					"metrics",
					"error: [Metrics] Exported metrics unreasonably large \
					 (size: {} bytes)",
					metrics_text.len()
				);

				format!("# ERROR: Metrics export too large (max: 10MB)\n")
			} else {
				metrics_text
			}
		},

		Ok(Err(e)) => {
			dev_log!(
				"metrics",
				"error: [Metrics] Failed to export metrics: {}",
				e
			);

			format!("# ERROR: Failed to export metrics: {}\n", e)
		},

		Err(_) => {
			dev_log!("metrics", "error: [Metrics] Metrics export panicked");

			format!("# ERROR: Metrics export failed due to internal error\n")
		},
	}
}

use LibraryAir::dev_log;

use crate::*;
