//! # Metrics::MetricsData: one structured metrics snapshot
//!
//! ## Contract
//!
//! - `MetricsData`: serializable snapshot with `timestamp` (milliseconds since
//!   the UNIX epoch), request and error counts, memory, CPU, connection and
//!   thread figures, per-subsystem counters and latency figures.
//! - `SuccessRate(&self) -> f64`: `requests_successful / requests_total` as a
//!   percentage; `100.0` when `requests_total` is 0.
//! - `DownloadSuccessRate(&self) -> f64`: `downloads_completed /
//!   downloads_total` as a percentage; `100.0` when `downloads_total` is 0.
//! - `ErrorRate(&self) -> f64`: `errors_total / requests_total` as a
//!   percentage; `0.0` when `requests_total` is 0.
//!
//! ## Limits
//!
//! - The rates are percentages (`0.0` to `100.0`), not fractions.
//! - A snapshot with no recorded requests reports a `100.0` success rate and a
//!   `0.0` error rate.
//! - The struct carries no per-error-type breakdown and validates no field.

use serde::{Deserialize, Serialize};

/// Structured metrics data for serialization.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsData {

	/// Snapshot time in milliseconds since the UNIX epoch.
	pub timestamp:u64,

	/// Total requests recorded.
	pub requests_total:u64,

	/// Requests recorded as successful.
	pub requests_successful:u64,

	/// Requests recorded as failed.
	pub requests_failed:u64,

	/// Total errors recorded.
	pub errors_total:u64,

	/// Memory usage in bytes.
	pub memory_bytes:u64,

	/// CPU usage as a percentage.
	pub cpu_percent:f64,

	/// Active connection count.
	pub active_connections:u64,

	/// Active thread count.
	pub active_threads:u64,

	/// Authentication operations recorded.
	pub authentication_operations:u64,

	/// Authentication failures recorded.
	pub authentication_failures:u64,

	/// Downloads started.
	pub downloads_total:u64,

	/// Downloads completed successfully.
	pub downloads_completed:u64,

	/// Downloads that failed.
	pub downloads_failed:u64,

	/// Total bytes downloaded.
	pub downloads_bytes:u64,

	/// Indexing operations recorded.
	pub indexing_operations:u64,

	/// Indexed entries in the latest indexing operation.
	pub indexing_entries:u64,

	/// Update checks performed.
	pub updates_checked:u64,

	/// Updates applied.
	pub updates_applied:u64,

	/// Average request latency in milliseconds.
	pub latency_avg_ms:f64,

	/// Minimum request latency in milliseconds.
	pub latency_min_ms:u64,

	/// Maximum request latency in milliseconds.
	pub latency_max_ms:u64,
}

impl MetricsData {

	/// `requests_successful / requests_total` as a percentage; `100.0` when
	/// `requests_total` is 0.
	pub fn SuccessRate(&self) -> f64 {
		if self.requests_total == 0 {
			return 100.0;
		}

		(self.requests_successful as f64 / self.requests_total as f64) * 100.0
	}

	/// `downloads_completed / downloads_total` as a percentage; `100.0` when
	/// `downloads_total` is 0.
	pub fn DownloadSuccessRate(&self) -> f64 {
		if self.downloads_total == 0 {
			return 100.0;
		}

		(self.downloads_completed as f64 / self.downloads_total as f64) * 100.0
	}

	/// `errors_total / requests_total` as a percentage; `0.0` when
	/// `requests_total` is 0.
	pub fn ErrorRate(&self) -> f64 {
		if self.requests_total == 0 {
			return 0.0;
		}

		(self.errors_total as f64 / self.requests_total as f64) * 100.0
	}
}
