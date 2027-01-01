//! # LibraryAir::Client::AirClient::DTO::AirMetrics: daemon metrics
//!
//! ## Contract
//!
//! - `DTOAirMetrics`: plain record of Air daemon metrics: memory MB, CPU
//!   percent, network Mbps, disk MB and average response time.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns sampling and the
//!   client owns populating it.

/// Plain record of Air daemon metrics.
#[derive(Debug, Clone)]
pub struct DTOAirMetrics {
	/// Memory usage in megabytes.
	pub memory_usage_mb: f64,

	/// CPU usage percentage.
	pub cpu_usage_percent: f64,

	/// Network usage in megabits per second.
	pub network_usage_mbps: f64,

	/// Disk usage in megabytes.
	pub disk_usage_mb: f64,

	/// Average response time.
	pub average_response_time: f64,
}
