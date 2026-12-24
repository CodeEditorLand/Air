impl Struct {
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
