//! # HealthCheck::Record::HealthStatistics: the health tally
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

pub mod OverallHealthPercentage;

/// Health statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordHealthStatistics {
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

use serde::{Deserialize, Serialize};
