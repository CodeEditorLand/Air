//! # Air::Client::AirClient::AirStatus: daemon status snapshot
//!
//! ## What this is
//!
//! A plain snapshot of the Air daemon: version, uptime, request counters,
//! average response time, memory/CPU usage and active requests.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the daemon owns sampling.

#[derive(Debug, Clone)]
pub struct Struct {
	pub version:String,

	pub uptime_seconds:u64,

	pub total_requests:u64,

	pub successful_requests:u64,

	pub failed_requests:u64,

	pub average_response_time:f64,

	pub memory_usage_mb:f64,

	pub cpu_usage_percent:f64,

	pub active_requests:u32,
}
