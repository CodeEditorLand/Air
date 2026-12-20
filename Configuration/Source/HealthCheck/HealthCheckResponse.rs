//! # HealthCheck::HealthCheckResponse: the answer to a health query
//!
//! ## Contract
//!
//! - `HealthCheckResponse`: overall status, per-service health map, statistics,
//!   performance indicators, resource warnings and timestamp.
//! - `new(<OverallStatus>, <ServiceHealth>, <Statistics>) -> Self`: fills the
//!   fields with default indicators, no warnings and the current time.
//! - `WithPerformanceIndicators(self, <Indicators>) -> Self`: replaces the
//!   indicators and returns the response.
//! - `WithResourceWarnings(self, <Warnings>) -> Self`: replaces the warnings
//!   and returns the response.
//!
//! ## Limits
//!
//! - `new` takes `OverallStatus` from the caller and never reconciles it with
//!   `ServiceHealth`; nothing here checks that the summary matches its parts.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Utility;

use super::{
	HealthStatistics::HealthStatistics,
	HealthStatus::Enum as HealthStatus,
	PerformanceIndicators::PerformanceIndicators,
	ResourceWarning::Struct as ResourceWarning,
	ServiceHealth::Struct as ServiceHealth,
};

/// Health check response for gRPC.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResponse {

	/// Aggregate status reported by the caller.
	pub OverallStatus:HealthStatus,

	/// Health of each service, keyed by service name.
	pub ServiceHealth:HashMap<String, ServiceHealth>,

	/// Aggregate check statistics.
	pub Statistics:HealthStatistics,

	/// Performance degradation indicators.
	pub PerformanceIndicators:PerformanceIndicators,

	/// Resource warnings, if any.
	pub ResourceWarnings:Vec<ResourceWarning>,

	/// Response time in milliseconds since the UNIX epoch.
	pub Timestamp:u64,
}

impl HealthCheckResponse {

	/// Create a response with default performance indicators, no resource
	/// warnings and the current timestamp.
	pub fn new(
		OverallStatus:HealthStatus,

		ServiceHealth:HashMap<String, ServiceHealth>,

		Statistics:HealthStatistics,
	) -> Self {
		Self {
			OverallStatus,

			PerformanceIndicators:PerformanceIndicators::default(),

			ResourceWarnings:Vec::new(),

			ServiceHealth,

			Statistics,

			Timestamp:Utility::CurrentTimestamp(),
		}
	}

	/// Replace `PerformanceIndicators` and return the response.
	pub fn WithPerformanceIndicators(
		mut self,

		indicators:PerformanceIndicators,
	) -> Self {
		self.PerformanceIndicators = indicators;

		self
	}

	/// Replace `ResourceWarnings` and return the response.
	pub fn WithResourceWarnings(
		mut self,

		warnings:Vec<ResourceWarning>,
	) -> Self {
		self.ResourceWarnings = warnings;

		self
	}
}
