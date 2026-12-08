//! # HealthCheck::HealthCheckLevel: how deep a check goes
//!
//! ## What this is
//!
//! Three depths: the process is alive, it answers requests, or it performs its
//! core function.
//!
//! ## What it refuses
//!
//! - An implied depth: the level names what was actually proven, so a passing
//!   `Alive` check cannot be read as `Functional`.

use serde::{Deserialize, Serialize};

/// Health check level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthCheckLevel {
	/// Basic liveness check
	Alive,

	/// Service responds to requests
	Responsive,

	/// Service performs its core function
	Functional,
}
