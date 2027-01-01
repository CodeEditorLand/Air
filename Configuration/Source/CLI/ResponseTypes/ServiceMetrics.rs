//! # LibraryAir::CLI::ResponseTypes::ServiceMetrics: per-service request metrics
//!
//! ## Contract
//!
//! - `ResponseTypesServiceMetrics`: serializable request counts and latency
//!   measurements for one service: total, success and failed requests, average
//!   and p99 latency.
//! - `MUST` serialize with the serde field names `name`, `requests_total`,
//!   `requests_success`, `requests_failed`, `average_latency_ms` and
//!   `p99_latency_ms`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns aggregation.

/// Per-service request counts and latency measurements.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesServiceMetrics {
	/// Service name.
	pub name: String,

	/// Total requests handled.
	pub requests_total: u64,

	/// Requests that succeeded.
	pub requests_success: u64,

	/// Requests that failed.
	pub requests_failed: u64,

	/// Average latency in milliseconds.
	pub average_latency_ms: f64,

	/// 99th-percentile latency in milliseconds.
	pub p99_latency_ms: f64,
}

use serde::{Deserialize, Serialize};
