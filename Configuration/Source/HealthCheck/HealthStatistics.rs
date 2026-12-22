//! # HealthCheck::HealthStatistics: the health tally
//!
//! ## Contract
//!
//! - `HealthStatistics`: service counts by status, `TotalChecks`,
//!   `AverageResponseTimeMs` and `SuccessRate`.
//! - `OverallHealthPercentage(&self) -> f64`: `HealthyServices / TotalServices`
//!   as a percentage; `0.0` when `TotalServices` is zero.
//!
//! ## Limits
//!
//! - Plain counters: nothing ties `TotalServices` to the sum of the three
//!   status counts or keeps `SuccessRate` beside `TotalChecks`;
//!   `HealthCheckManager::GetHealthStatistics` fills them.
//! - `SuccessRate` is counted in healthy records out of all history records,
//!   not out of checks that ran.

use serde::{Deserialize, Serialize};

/// Health statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatistics {

	/// Services registered for monitoring.
	pub TotalServices:usize,

	/// Services whose last status is `Healthy`.
	pub HealthyServices:usize,

	/// Services whose last status is `Degraded`.
	pub DegradedServices:usize,

	/// Services whose last status is `Unhealthy`.
	pub UnhealthyServices:usize,

	/// Records currently held in the history.
	pub TotalChecks:usize,

	/// Mean response time across history records, in milliseconds.
	pub AverageResponseTimeMs:f64,

	/// Healthy records as a percentage of all history records.
	pub SuccessRate:f64,
}

impl HealthStatistics {

	/// Healthy services as a percentage of all services; `0.0` when none are
	/// registered.
	pub fn OverallHealthPercentage(&self) -> f64 {
		if self.TotalServices == 0 {
			return 0.0;
		}

		(self.HealthyServices as f64 / self.TotalServices as f64) * 100.0
	}
}
