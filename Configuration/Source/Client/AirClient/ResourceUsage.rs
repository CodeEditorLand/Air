//! # Air::Client::AirClient::ResourceUsage: daemon resource usage
//!
//! ## What this is
//!
//! A plain record of Air daemon resource usage: memory MB, CPU percent, disk
//! MB, network Mbps, thread count and open file handles.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the daemon owns sampling.

#[derive(Debug, Clone)]
pub struct Struct {
	pub memory_usage_mb:f64,

	pub cpu_usage_percent:f64,

	pub disk_usage_mb:f64,

	pub network_usage_mbps:f64,

	pub thread_count:u32,

	pub open_file_handles:u32,
}
