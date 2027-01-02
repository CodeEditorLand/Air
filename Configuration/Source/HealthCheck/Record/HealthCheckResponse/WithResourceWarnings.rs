//! # HealthCheck::Record::HealthCheckResponse::WithResourceWarnings: replace `ResourceWarnings` and return the response

impl RecordHealthCheckResponseRow {
	/// Replace `ResourceWarnings` and return the response.
	pub fn WithResourceWarnings(
		mut self,

		warnings: Vec<ResourceWarning>,
	) -> Self {
		self.ResourceWarnings = warnings;

		self
	}
}

use serde::{Deserialize, Serialize};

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
