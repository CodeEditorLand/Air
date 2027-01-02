//! # HealthCheck::Manager::HealthCheckManager::Restartg::Restartg::GetOverallHealth: return `Unhealthy` when any service is unhealthy, else `Degraded` when any is degraded, else `Healthy` when any is healthy, else `Unknown`

impl ManagerHealthCheckManager {
	/// Return `Unhealthy` when any service is unhealthy, else `Degraded` when
	/// any is degraded, else `Healthy` when any is healthy, else `Unknown`.
	/// `Unknown` services are ignored.
	pub async fn GetOverallHealth(&self) -> HealthStatus {
		let mut HealthyCount = 0;

		let mut DegradedCount = 0;

		let mut UnhealthyCount = 0;

		let _ =
			self.ServiceHealth.scan::<String, ()>(.., |_, ServiceHealth| {
				match ServiceHealth.Body.Status {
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

use tokio::sync::RwLock;

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::ApplicationStateApplicationState as ApplicationState,
		ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
	},
	HealthCheck::{
		Contract::{
			HealthCheckLevel::ContractHealthCheckLevel as HealthCheckLevel,
			HealthStatus::ContractHealthStatus as HealthStatus,
		},
		Manager::HealthCheckManager::ManagerHealthCheckManager,
		Record::{
			HealthCheckConfig::HealthCheckConfiguration as HealthCheckConfig,
			HealthCheckRecord::HealthCheckRecordRow as HealthCheckRecord,
			HealthStatistics::HealthStatisticsRow as HealthStatistics,
			RecoveryAction::RecoveryActionRow as RecoveryAction,
			ServiceHealth::ServiceHealthRow as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
