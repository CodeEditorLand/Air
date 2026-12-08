//! # HealthCheck::PerformanceIndicators: how the system is degrading
//!
//! ## What this is
//!
//! Latency at the 99th and 95th percentile, throughput, error rate, the
//! resulting degradation level, and which service is the bottleneck if one is
//! identifiable.
//!
//! ## What it refuses
//!
//! - An unexplained level: `DegradationLevel` travels with the measurements
//!   that produced it, so the verdict can be checked against the numbers.
//! - A guessed bottleneck: `BottleneckService` stays `None` when no single
//!   service is responsible, rather than naming one arbitrarily.

use serde::{Deserialize, Serialize};

use super::DegradationLevel::Enum as DegradationLevel;

/// Performance degradation indicators
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceIndicators {
	pub ResponseTimeP99Ms:f64,

	pub ResponseTimeP95Ms:f64,

	pub RequestThroughputPerSec:f64,

	pub ErrorRatePercent:f64,

	pub DegradationLevel:DegradationLevel,

	pub BottleneckService:Option<String>,
}

impl Default for PerformanceIndicators {
	fn default() -> Self {
		Self {
			ResponseTimeP99Ms:0.0,

			ResponseTimeP95Ms:0.0,

			RequestThroughputPerSec:0.0,

			ErrorRatePercent:0.0,

			DegradationLevel:DegradationLevel::Optimal,

			BottleneckService:None,
		}
	}
}
