//! # HealthCheck::HealthStatus: the verdict on one service
//!
//! ## What this is
//!
//! Four states: healthy, degraded but functional, unhealthy, and unknown.
//!
//! ## What it refuses
//!
//! - A guess: `Unknown` is a state in its own right, so a service that was never
//!   checked cannot be reported as healthy.

use serde::{Deserialize, Serialize};

/// Health status enum
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HealthStatus {
	/// Service is healthy
	Healthy,

	/// Service is degraded but functional
	Degraded,

	/// Service is unhealthy
	Unhealthy,

	/// Service is unknown/unchecked
	Unknown,
}
