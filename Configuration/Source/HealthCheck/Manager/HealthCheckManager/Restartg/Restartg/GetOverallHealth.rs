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

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::Struct as ApplicationState,
		ServiceStatus::Enum as ServiceStatus,
	},
	HealthCheck::{
		Contract::{
			HealthCheckLevel::Enum as HealthCheckLevel,
			HealthStatus::Enum as HealthStatus,
		},
		Manager::HealthCheckManager::Struct,
		Record::{
			HealthCheckConfig::Struct as HealthCheckConfig,
			HealthCheckRecord::Struct as HealthCheckRecord,
			HealthStatistics::Struct as HealthStatistics,
			RecoveryAction::Struct as RecoveryAction,
			ServiceHealth::Struct as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
