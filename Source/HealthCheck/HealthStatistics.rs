//! # HealthCheck::HealthStatistics: the health tally
//!
//! ## What this is
//!
//! How many services exist and how they are split across healthy, degraded and
//! unhealthy, plus the number of checks run, the average response time and the
//! success rate.
//!
//! ## What it refuses
//!
//! - A rate without its base: `TotalChecks` travels with `SuccessRate`, so a
//!   percentage cannot be quoted without the number of checks behind it.

use serde::{Deserialize, Serialize};

/// Health statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatistics {
	pub TotalServices:usize,

	pub HealthyServices:usize,

	pub DegradedServices:usize,

	pub UnhealthyServices:usize,

	pub TotalChecks:usize,

	pub AverageResponseTimeMs:f64,

	pub SuccessRate:f64,
}

impl HealthStatistics {
	/// Get overall health percentage
	pub fn OverallHealthPercentage(&self) -> f64 {
		if self.TotalServices == 0 {
			return 0.0;
		}

		(self.HealthyServices as f64 / self.TotalServices as f64) * 100.0
	}
}
