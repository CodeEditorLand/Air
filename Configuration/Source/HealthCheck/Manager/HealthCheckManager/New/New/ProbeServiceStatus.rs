impl Struct {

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
