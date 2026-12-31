impl ManagerHealthCheckManager {
	/// Map a service's recorded lifecycle status in `ApplicationState` to a
	/// health verdict.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn ProbeServiceStatus(
		&self,

		ServiceName:&str,

		Label:&str,
	) -> (HealthStatus, Option<String>) {
		let Some(State) = self.State.get() else {
			return (
				HealthStatus::Unhealthy,
				Some(format!("{} service state unavailable", Label)),
			);
		};

		match State.GetServiceStatus(ServiceName).await {
			Some(ServiceStatus::Running) => (HealthStatus::Healthy, None),

			Some(ServiceStatus::Starting) => {
				(
					HealthStatus::Degraded,
					Some(format!("{} service is starting", Label)),
				)
			},

			Some(ServiceStatus::Stopping) => {
				(
					HealthStatus::Unhealthy,
					Some(format!("{} service is stopping", Label)),
				)
			},

			Some(ServiceStatus::Stopped) => {
				(
					HealthStatus::Unhealthy,
					Some(format!("{} service is stopped", Label)),
				)
			},

			Some(ServiceStatus::Error(e)) => {
				(
					HealthStatus::Unhealthy,
					Some(format!("{} service error: {}", Label, e)),
				)
			},

			None => {
				(
					HealthStatus::Unhealthy,
					Some(format!("{} service status unavailable", Label)),
				)
			},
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
			HealthCheckRecord::RecordHealthCheckRecord as HealthCheckRecord,
			HealthStatistics::RecordHealthStatistics as HealthStatistics,
			RecoveryAction::RecordRecoveryAction as RecoveryAction,
			ServiceHealth::RecordServiceHealthRow as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
