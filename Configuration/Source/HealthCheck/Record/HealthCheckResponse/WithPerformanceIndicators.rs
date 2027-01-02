//! # HealthCheck::Record::HealthCheckResponse::WithPerformanceIndicators: replace `PerformanceIndicators` and return the response

impl RecordHealthCheckResponseRow {
	/// Replace `PerformanceIndicators` and return the response.
	pub fn WithPerformanceIndicators(
		mut self,

		indicators: PerformanceIndicators,
	) -> Self {
		self.PerformanceIndicators = indicators;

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
