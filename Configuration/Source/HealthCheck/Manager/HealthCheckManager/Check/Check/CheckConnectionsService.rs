impl Struct {
	/// Probe the connections service from the application's connection health
	/// report.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn CheckConnectionsService(&self) -> (HealthStatus, Option<String>) {
		dev_log!(
			"lifecycle",
			"[HealthCheck] Checking connections service health"
		);

		let Some(State) = self.State.get() else {
			return (
				HealthStatus::Unhealthy,
				Some("Connections service state unavailable".to_string()),
			);
		};

		if let Some(ServiceStatus::Error(e)) =
			State.GetServiceStatus("connections").await
		{
			return (
				HealthStatus::Unhealthy,
				Some(format!("Connections service error: {}", e)),
			);
		}

		let Report = State.GetConnectionHealthReport().await;

		if Report.StaleConnection > 0 {
			return (
				HealthStatus::Degraded,
				Some(format!(
					"{} stale connection(s) detected",
					Report.StaleConnection
				)),
			);
		}

		if Report.TotalConnection > 0 && Report.HealthyConnection == 0 {
			return (
				HealthStatus::Degraded,
				Some(format!(
					"no healthy connections among {}",
					Report.TotalConnection
				)),
			);
		}

		dev_log!("lifecycle", "[HealthCheck] Connections service healthy");

		(HealthStatus::Healthy, None)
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
