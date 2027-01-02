//! # HealthCheck::Record::HealthStatistics::OverallHealthPercentage: healthy services as a percentage of all services; `0.0` when none are registered

impl RecordHealthStatistics {
	/// Healthy services as a percentage of all services; `0.0` when none are
	/// registered.
	pub fn OverallHealthPercentage(&self) -> f64 {
		if self.TotalServices == 0 {
			return 0.0;
		}

		(self.HealthyServices as f64 / self.TotalServices as f64) * 100.0
	}
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Record::HealthStatistics::RecordHealthStatistics;
