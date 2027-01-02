//! # HealthCheck::Record::HealthCheckResponse::New: create a response with default performance indicators, no resource warnings and the current timestamp

impl RecordHealthCheckResponseRow {
	/// Create a response with default performance indicators, no resource
	/// warnings and the current timestamp.
	pub fn new(
		OverallStatus: HealthStatus,

		ServiceHealth: BBTreeMap<String, ServiceHealth>,

		Statistics: HealthStatistics,
	) -> Self {
		Self {
			OverallStatus,

			PerformanceIndicators: PerformanceIndicators::default(),

			ResourceWarnings: Vec::new(),

			ServiceHealth,

			Statistics,

			Timestamp: Utility::CurrentTimestamp(),
		}
	}
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::{
	HealthCheck::{
		Contract::HealthStatus::ContractHealthStatus as HealthStatus,
		Record::{
			HealthCheckResponse::RecordHealthCheckResponseRow,
			HealthStatistics::RecordHealthStatistics as HealthStatistics,
			PerformanceIndicators::RecordPerformanceIndicators as PerformanceIndicators,
			ResourceWarning::RecordResourceWarning as ResourceWarning,
			ServiceHealth::RecordServiceHealthRow as ServiceHealth,
		},
	},
	Utility,
};
