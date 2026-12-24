impl Struct {
	/// Return `Unhealthy` when any service is unhealthy, else `Degraded` when
	/// any is degraded, else `Healthy` when any is healthy, else `Unknown`.
	/// `Unknown` services are ignored.
	pub async fn GetOverallHealth(&self) -> HealthStatus {
		let mut HealthyCount = 0;

		let mut DegradedCount = 0;

		let mut UnhealthyCount = 0;

		let _ =
			self.ServiceHealth.scan::<String, ()>(.., |_, ServiceHealth| {
				match ServiceHealth.Status {
					HealthStatus::Healthy => HealthyCount += 1,

					HealthStatus::Degraded => DegradedCount += 1,

					HealthStatus::Unhealthy => UnhealthyCount += 1,

					HealthStatus::Unknown => {},
				}

				std::ops::ControlFlow::Continue(())
			});

		if UnhealthyCount > 0 {
			HealthStatus::Unhealthy
		} else if DegradedCount > 0 {
			HealthStatus::Degraded
		} else if HealthyCount > 0 {
			HealthStatus::Healthy
		} else {
			HealthStatus::Unknown
		}
	}
}

use std::sync::{Arc, OnceLock};
use bbtree::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct as ApplicationState;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::HealthCheck::Record::HealthCheckConfig::Struct as HealthCheckConfig;
use crate::HealthCheck::Contract::HealthCheckLevel::Enum as HealthCheckLevel;
use crate::HealthCheck::Record::HealthCheckRecord::Struct as HealthCheckRecord;
use crate::HealthCheck::Record::HealthStatistics::Struct as HealthStatistics;
use crate::HealthCheck::Contract::HealthStatus::Enum as HealthStatus;
use crate::HealthCheck::Record::RecoveryAction::Struct as RecoveryAction;
use crate::HealthCheck::Record::ServiceHealth::Struct as ServiceHealth;
use crate::HealthCheck::Manager::HealthCheckManager::Struct;
