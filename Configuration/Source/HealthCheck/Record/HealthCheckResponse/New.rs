impl Struct {
	/// Create a response with default performance indicators, no resource
	/// warnings and the current timestamp.
	pub fn new(
		OverallStatus:HealthStatus,

		ServiceHealth:BBTreeMap<String, ServiceHealth>,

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

use bbtree::unsync::BBTreeMap;
