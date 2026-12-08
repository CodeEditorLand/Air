//! # HealthCheck::DegradationLevel: how far a service has fallen
//!
//! ## What this is
//!
//! Four ordered levels - optimal, acceptable, degraded, critical - describing a
//! service's distance from healthy.
//!
//! ## What it refuses
//!
//! - A silent slide: the levels are ordered, so a report can say how far a
//!   service has fallen rather than only that something is wrong.

use serde::{Deserialize, Serialize};

/// Degradation levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DegradationLevel {
	Optimal,

	Acceptable,

	Degraded,

	Critical,
}
