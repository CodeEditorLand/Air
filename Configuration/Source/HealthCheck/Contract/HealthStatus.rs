//! # HealthCheck::Contract::HealthStatus: the verdict on one service
//!
//! ## Contract
//!
//! - `Enum { Healthy, Degraded, Unhealthy, Unknown }`: the four verdicts.
//! - `MUST NOT` report an unchecked service as healthy: `Unknown` is its own
//!   variant (mechanism: enum type).
//!
//! ## Limits
//!
//! - Carries no detection logic; `HealthCheckManager` sets the verdict.

/// Health status of one service.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContractHealthStatus {

	/// Service is healthy.
	Healthy,

	/// Service is degraded but functional.
	Degraded,

	/// Service is unhealthy.
	Unhealthy,

	/// Service is unknown or has not been checked.
	Unknown,
}

impl ContractHealthStatus {

	/// Health support score in 0..=100 for ContainerMeasure rows.
	pub fn Support_Score(&self) -> f64 {
		match self {
			Self::Healthy => 100.0,

			Self::Degraded => 50.0,

			Self::Unhealthy | Self::Unknown => 0.0,
		}
	}

	/// Whether the service is healthy.
	pub fn Is_Healthy(&self) -> bool {
		matches!(self, Self::Healthy)
	}
}

use serde::{Deserialize, Serialize};
