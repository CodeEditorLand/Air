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
use crate::Utility;
use crate::HealthCheck::Record::HealthStatistics::Struct as HealthStatistics;
use crate::HealthCheck::Contract::HealthStatus::Enum as HealthStatus;
use crate::HealthCheck::Record::PerformanceIndicators::Struct as PerformanceIndicators;
use crate::HealthCheck::Record::ResourceWarning::Struct as ResourceWarning;
use crate::HealthCheck::Record::ServiceHealth::Struct as ServiceHealth;
use crate::HealthCheck::Record::HealthCheckResponse::Struct;
