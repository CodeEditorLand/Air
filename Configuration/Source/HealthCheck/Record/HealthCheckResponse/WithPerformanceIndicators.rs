impl Struct {

	/// Replace `PerformanceIndicators` and return the response.
	pub fn WithPerformanceIndicators(
		mut self,

		indicators:PerformanceIndicators,
	) -> Self {
		self.PerformanceIndicators = indicators;

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{
	HealthCheck::{
		Contract::HealthStatus::Enum as HealthStatus,
		Record::{
			HealthCheckResponse::Struct,
			HealthStatistics::Struct as HealthStatistics,
			PerformanceIndicators::Struct as PerformanceIndicators,
			ResourceWarning::Struct as ResourceWarning,
			ServiceHealth::Struct as ServiceHealth,
		},
	},
	Utility,
};
