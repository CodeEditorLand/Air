//! # HealthCheck::Manager::HealthCheckManager::Check::Check::CheckConnectionsService: probe the connections service from the application's connection health report

impl ManagerHealthCheckManager {
	/// Probe the connections service from the application's connection health
	/// report.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn CheckConnectionsService(
		&self,
	) -> (HealthStatus, Option<String>) {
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
