//! # ApplicationState::PerformanceMetrics: request counts and timings
//!
//! ## What this is
//!
//! How many requests ran, how many succeeded and failed, the average response
//! time, how long the process has been up, and when the sample was taken.
//!
//! ## What it refuses
//!
//! - A success rate without its denominator: `TotalRequest` travels with the
//!   successful and failed counts, so a rate cannot be quoted without the total
//!   it came from.
//! - A figure without an age: `LastUpdated` travels with the numbers.

use serde::{Deserialize, Serialize};

/// Performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
	pub TotalRequest:u64,

	pub SuccessfulRequest:u64,

	pub FailedRequest:u64,

	pub AverageResponseTime:f64,

	pub UptimeSeconds:u64,

	pub LastUpdated:u64,
}
