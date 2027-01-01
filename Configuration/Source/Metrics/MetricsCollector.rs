//! # Metrics::MetricsCollector: the process's counters
//!
//! ## Contract
//!
//! - `MetricsCollector`: shared counters for requests, latency, errors,
//!   resources and per-subsystem operations; `Clone` shares every counter
//!   through `Arc`, so a clone sees the same values.
//! - `new() -> Result<Self>` and `Default`: zero every counter, set
//!   `request_latency_min_ms` to `u64::MAX`, and build an aggregation validator
//!   with a 3600-second window.
//! - `RecordRequestSuccess(<LatencySeconds>)` and
//!   `RecordRequestFailure(<ErrorType>, <LatencySeconds>)`: increment the
//!   request and latency counters with `fetch_add`; a failure also increments
//!   `errors_total` and `errors_by_type` under the redacted error type.
//! - `UpdateResourceMetrics(<MemoryBytes>, <CPUPercent>, <ActiveConns>,
//!   <ActiveThreads>)`: stores memory, CPU in hundredths of a percent,
//!   connections and threads.
//! - `ExportMetrics(&self) -> Result<String>`: renders the request, error,
//!   resource, authentication, download, indexing and update counters as
//!   Prometheus text lines, plus the request latency average/min/max gauges and
//!   one `air_errors_by_type_total{error_type="..."}` counter per redacted
//!   error type.
//! - `GetMetricsData(&self) -> MetricsData`: snapshots the counters with
//!   `timestamp` from `Utility::CurrentTimestamp`.
//! - `MUST` store CPU as hundredths of a percent (mechanism: `* 100.0` on store
//!   and `/ 100.0` on snapshot).
//! - Refuses `<ErrorType>` containing `password`, `token` or `secret` when it
//!   is stored: `RedactErrorType` maps it to `sensitive_error` (mechanism: the
//!   `contains` checks in `RedactErrorType`).
//!
//! ## Limits
//!
//! - `ExportMetrics` always returns `Ok`; it does not use a fallible encoder.
//!   The minimum latency gauge is reported as `0` until the first request is
//!   recorded, and label values are escaped for backslash, quote and newline.
//! - `ValidateAggregation` never rejects a sample: the validator returns
//!   `Ok(())` always, and a poisoned aggregator lock is logged and treated as
//!   `Ok(())`.
//! - Recording paths use `fetch_add` directly and never go through
//!   `MetricGuard`, so a counter can wrap on overflow.
//! - `latency_min_ms` stays `u64::MAX` until the first request is recorded.
//! - `Reset` exists only under `#[cfg(test)]` and leaves `errors_by_type` and
//!   the aggregator untouched.

pub mod New;

pub mod Update;

pub mod Record;

pub mod Get;

/// MetricsCollector for collecting and exporting Prometheus metrics with
/// thread safety.
#[derive(Debug, Clone)]
pub struct MetricsMetricsCollector {
	/// Total requests recorded.
	pub(crate) requests_total: Arc<AtomicU64>,

	/// Requests recorded as successful.
	pub(crate) requests_successful: Arc<AtomicU64>,

	/// Requests recorded as failed.
	pub(crate) requests_failed: Arc<AtomicU64>,

	/// Sum of recorded request latencies in milliseconds.
	pub(crate) request_latency_sum_ms: Arc<AtomicU64>,

	/// Number of recorded request latencies.
	pub(crate) request_latency_count: Arc<AtomicU64>,

	/// Minimum recorded latency in milliseconds; `u64::MAX` until the first
	/// request.
	pub(crate) request_latency_min_ms: Arc<AtomicU64>,

	/// Maximum recorded latency in milliseconds.
	pub(crate) request_latency_max_ms: Arc<AtomicU64>,

	/// Total errors recorded.
	pub(crate) errors_total: Arc<AtomicU64>,

	/// Error counts keyed by redacted error type; never exported.
	pub(crate) errors_by_type: Arc<bbtree::BBTreeMap<String, u64>>,

	/// Memory usage in bytes.
	pub(crate) memory_usage_bytes: Arc<AtomicI64>,

	/// CPU usage in hundredths of a percent.
	pub(crate) cpu_usage_percent: Arc<AtomicU64>,

	/// Active connection count.
	pub(crate) active_connections: Arc<AtomicU64>,

	/// Active thread count.
	pub(crate) threads_active: Arc<AtomicU64>,

	/// Authentication operations recorded.
	pub(crate) authentication_operations: Arc<AtomicU64>,

	/// Authentication failures recorded.
	pub(crate) authentication_failures: Arc<AtomicU64>,

	/// Downloads started.
	pub(crate) downloads_total: Arc<AtomicU64>,

	/// Downloads completed successfully.
	pub(crate) downloads_completed: Arc<AtomicU64>,

	/// Downloads that failed.
	pub(crate) downloads_failed: Arc<AtomicU64>,

	/// Total bytes downloaded.
	pub(crate) downloads_bytes_total: Arc<AtomicU64>,

	/// Indexing operations recorded.
	pub(crate) indexing_operations: Arc<AtomicU64>,

	/// Indexed entries in the latest indexing operation.
	pub(crate) indexing_entries: Arc<AtomicI64>,

	/// Update checks performed.
	pub(crate) updates_checked: Arc<AtomicU64>,

	/// Updates applied.
	pub(crate) updates_applied: Arc<AtomicU64>,

	/// Aggregation validator behind a mutex; `ValidateAggregation` runs it.
	pub(crate) aggregator: Arc<std::sync::Mutex<AggregationValidator>>,
}

use std::sync::{
	Arc,
	atomic::{AtomicI64, AtomicU64, Ordering},
};

use crate::{
	AirError,
	Metrics::{
		AggregationValidator::MetricsAggregationValidator as AggregationValidator,
		MinMaxUpdate::MinMaxUpdate,
	},
	Result,
	dev_log,
};
