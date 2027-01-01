//! # LibraryAir::Client::AirClient::DTO::ResourceUsage: daemon resource usage
//!
//! ## Contract
//!
//! - `DTOResourceUsageRow`: plain record of Air daemon resource usage: memory
//!   MB, CPU percent, disk MB, network Mbps, thread count and open file
//!   handles.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns sampling and the
//!   client owns populating it.

#[derive(Debug, Clone)]
pub struct DTOResourceUsageRow {
	/// Memory usage in megabytes.
	pub memory_usage_mb: f64,

	/// CPU usage percentage.
	pub cpu_usage_percent: f64,

	/// Disk usage in megabytes.
	pub disk_usage_mb: f64,

	/// Network usage in megabits per second.
	pub network_usage_mbps: f64,

	/// Thread count; the daemon response does not carry it, so the client sets
	/// `0`.
	pub thread_count: u32,

	/// Open file handles; the daemon response does not carry it, so the client
	/// sets `0`.
	pub open_file_handles: u32,
}
