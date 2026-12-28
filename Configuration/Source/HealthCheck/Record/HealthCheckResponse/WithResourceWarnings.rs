impl Struct {

	/// Replace `ResourceWarnings` and return the response.
	pub fn WithResourceWarnings(
		mut self,

		warnings:Vec<ResourceWarning>,
	) -> Self {
		self.ResourceWarnings = warnings;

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
