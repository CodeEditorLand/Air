//! # HealthCheck::Record::HealthCheckResponse: the answer to a health query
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

pub mod New;

pub mod WithPerformanceIndicators;

pub mod WithResourceWarnings;

/// Health check response for gRPC.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordHealthCheckResponseRow {
	/// Aggregate status reported by the caller.
	pub OverallStatus: HealthStatus,

	/// Health of each service, keyed by service name.
	pub ServiceHealth: BBTreeMap<String, ServiceHealth>,

	/// Aggregate check statistics.
	pub Statistics: HealthStatistics,

	/// Performance degradation indicators.
	pub PerformanceIndicators: PerformanceIndicators,

	/// Resource warnings, if any.
	pub ResourceWarnings: Vec<ResourceWarning>,

	/// Response time in milliseconds since the UNIX epoch.
	pub Timestamp: u64,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::{
	HealthCheck::{
		Contract::HealthStatus::ContractHealthStatus as HealthStatus,
		Record::{
			HealthStatistics::RecordHealthStatistics as HealthStatistics,
			PerformanceIndicators::RecordPerformanceIndicators as PerformanceIndicators,
			ResourceWarning::RecordResourceWarning as ResourceWarning,
			ServiceHealth::RecordServiceHealthRow as ServiceHealth,
		},
	},
	Utility,
};
