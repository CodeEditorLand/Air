use serde::{Deserialize, Serialize};
use crate::HealthCheck::Contract::DegradationLevel::Enum as DegradationLevel;
use crate::HealthCheck::Record::PerformanceIndicators::Struct;

impl Default for Struct {
	fn default() -> Self {
		Self {
			BottleneckService:None,

			DegradationLevel:DegradationLevel::Optimal,

			ErrorRatePercent:0.0,

			RequestThroughputPerSec:0.0,

			ResponseTimeP95Ms:0.0,

			ResponseTimeP99Ms:0.0,
		}
	}
}
