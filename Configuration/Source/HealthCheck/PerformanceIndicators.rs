//! # HealthCheck::PerformanceIndicators: how the system is degrading
//!
//! ## Contract
//!
//! - `PerformanceIndicators`: p99 and p95 latency, throughput, error rate, the
//!   `DegradationLevel` and an optional `BottleneckService`.
//! - `Default`: all measurements `0.0`, `DegradationLevel::Optimal`,
//!   `BottleneckService` `None`.
//!
//! ## Limits
//!
//! - Nothing in Air computes these values; callers supply the measurements and
//!   `HealthCheckResponse::new` fills the default.
//! - `BottleneckService` is left to the caller; nothing decides it here.

use serde::{Deserialize, Serialize};

use super::DegradationLevel::Enum as DegradationLevel;

/// Performance degradation indicators.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceIndicators {

	/// 99th percentile response time in milliseconds.
	pub ResponseTimeP99Ms:f64,

	/// 95th percentile response time in milliseconds.
	pub ResponseTimeP95Ms:f64,

	/// Requests served per second.
	pub RequestThroughputPerSec:f64,

	/// Error rate as a percentage.
	pub ErrorRatePercent:f64,

	/// Degradation level derived from the measurements.
	pub DegradationLevel:DegradationLevel,

	/// Service identified as the bottleneck, when one is.
	pub BottleneckService:Option<String>,
}

impl Default for PerformanceIndicators {

	fn default() -> Self {
		Self {
			BottleneckService:None,

			DegradationLevel:DegradationLevel::Optimal,

			ErrorRatePercent:0.0,

			RequestThroughputPerSec:0.0,

			ResponseTimeP95Ms:0.0,

			ResponseTimeP99Ms:0.0,
		}
	}
}
