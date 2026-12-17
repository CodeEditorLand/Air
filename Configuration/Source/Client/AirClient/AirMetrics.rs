//! # Air::Client::AirClient::AirMetrics: daemon metrics
//!
//! ## What this is
//!
//! A plain record of Air daemon metrics: memory MB, CPU percent, network
//! Mbps, disk MB and average response time.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the daemon owns sampling.

#[derive(Debug, Clone)]
pub struct Struct {
	pub memory_usage_mb:f64,

	pub cpu_usage_percent:f64,

	pub network_usage_mbps:f64,

	pub disk_usage_mb:f64,

	pub average_response_time:f64,
}
