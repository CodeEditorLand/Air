//! # LibraryAir::Client::AirClient::DTO::AirStatus: daemon status snapshot
//!
//! ## Contract
//!
//! - `DTOAirStatus`: plain snapshot of the Air daemon: version, uptime, request
//!   counters, average response time, memory/CPU usage and active requests.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns sampling and the
//!   client owns populating it.

/// Plain snapshot of the Air daemon.
#[derive(Debug, Clone)]
pub struct DTOAirStatus {
	/// Daemon version string.
	pub version: String,

	/// Daemon uptime in seconds.
	pub uptime_seconds: u64,

	/// Total requests handled.
	pub total_requests: u64,

	/// Requests that succeeded.
	pub successful_requests: u64,

	/// Requests that failed.
	pub failed_requests: u64,

	/// Average response time.
	pub average_response_time: f64,

	/// Memory usage in megabytes.
	pub memory_usage_mb: f64,

	/// CPU usage percentage.
	pub cpu_usage_percent: f64,

	/// Number of active requests.
	pub active_requests: u32,
}
