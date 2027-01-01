//! # LibraryAir::CLI::ResponseTypes::MetricsResponse: aggregated metrics snapshot
//!
//! ## Contract
//!
//! - `ResponseTypesMetricsResponse`: serializable performance snapshot with
//!   memory, CPU, disk, connection and request counters plus per-service
//!   metrics.
//! - `MUST` serialize with the serde field names `timestamp`, `memory_used_mb`,
//!   `memory_available_mb`, `cpu_usage_percent`, `disk_used_mb`,
//!   `disk_available_mb`, `active_connections`, `processed_requests`,
//!   `failed_requests` and `service_metrics`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns sampling.

/// Aggregated performance metrics snapshot.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesMetricsResponse {
	/// Timestamp string supplied by the daemon.
	pub timestamp: String,

	/// Memory in use, in megabytes.
	pub memory_used_mb: f64,

	/// Memory available, in megabytes.
	pub memory_available_mb: f64,

	/// CPU usage percentage.
	pub cpu_usage_percent: f64,

	/// Disk in use, in megabytes.
	pub disk_used_mb: u64,

	/// Disk available, in megabytes.
	pub disk_available_mb: u64,

	/// Number of active connections.
	pub active_connections: u32,

	/// Total processed requests.
	pub processed_requests: u64,

	/// Total failed requests.
	pub failed_requests: u64,

	/// Per-service metrics keyed by service name.
	pub service_metrics: BBTreeMap<String, ServiceMetrics>,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::CLI::ResponseTypes::ServiceMetrics::ResponseTypesServiceMetrics as ServiceMetrics;
