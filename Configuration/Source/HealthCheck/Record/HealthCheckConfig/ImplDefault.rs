//! # HealthCheck::Record::HealthCheckConfig::ImplDefault: `Default` for `HealthCheckConfiguration`

impl Default for HealthCheckConfiguration {
	fn default() -> Self {
		Self {
			ConsecutiveFailuresThreshold: 3,

			DefaultCheckInterval: 30,

			EnableAutoRecovery: true,

			HistoryRetention: 100,

			RecoveryTimeoutSec: 60,

			ResponseTimeThresholdMs: 5000,
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Record::HealthCheckConfig::HealthCheckConfiguration;
