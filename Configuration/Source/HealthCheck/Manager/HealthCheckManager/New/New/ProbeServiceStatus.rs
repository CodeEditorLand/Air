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
