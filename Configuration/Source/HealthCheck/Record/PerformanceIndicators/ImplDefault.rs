//! # HealthCheck::Record::PerformanceIndicators::ImplDefault: `Default` for `RecordPerformanceIndicators`

impl Default for RecordPerformanceIndicators {
	fn default() -> Self {
		Self {
			BottleneckService: None,

			DegradationLevel: DegradationLevel::Optimal,

			ErrorRatePercent: 0.0,

			RequestThroughputPerSec: 0.0,

			ResponseTimeP95Ms: 0.0,

			ResponseTimeP99Ms: 0.0,
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::{
	Contract::DegradationLevel::ContractDegradationLevel as DegradationLevel,
	Record::PerformanceIndicators::RecordPerformanceIndicators,
};
