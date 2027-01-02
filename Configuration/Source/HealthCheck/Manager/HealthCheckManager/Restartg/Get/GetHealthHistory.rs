//! # HealthCheck::Manager::HealthCheckManager::Restartg::Get::GetHealthHistory: return history records newest first, filtered to `service_name` when given and truncated to `limit` when given

impl ManagerHealthCheckManager {
	/// Return history records newest first, filtered to `service_name` when
	/// given and truncated to `limit` when given.
	pub async fn GetHealthHistory(
		&self,

		service_name: Option<&str>,

		limit: Option<usize>,
	) -> Vec<HealthCheckRecord> {
		let History = self.HealthHistory.read().await;

		let mut FilteredHistory: Vec<HealthCheckRecord> = match service_name {
			Some(service) => {
				History
					.iter()
					.filter(|Record| Record.Body.ServiceName == service)
					.cloned()
					.collect()
			},

			None => History.clone(),
		};

		// Reverse to get most recent first
		FilteredHistory.reverse();

		// Apply limit
		match limit {
			Some(limit) => {
				FilteredHistory.truncate(limit);
			},

			None => {},
		}

		FilteredHistory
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
