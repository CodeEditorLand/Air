//! # HealthCheck::Manager::HealthCheckManager::Check::Update::RecordHealthCheck: append a record with the current timestamp and drop the oldest entry when the list exceeds `HistoryRetention`

impl ManagerHealthCheckManager {
	/// Append a record with the current timestamp and drop the oldest entry
	/// when the list exceeds `HistoryRetention`.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn RecordHealthCheck(
		&self,

		ServiceName: &str,

		status: HealthStatus,

		ResponseTime: u64,

		ErrorMessage: &Option<String>,
	) {
		let mut history = self.HealthHistory.write().await;

		let Row = HealthCheckRecordBody {
			ErrorMessage: ErrorMessage.clone(),

			ResponseTimeMs: Some(ResponseTime),

			ServiceName: ServiceName.to_string(),

			Status: status,

			Timestamp: Utility::CurrentTimestamp(),
		}
		.Into_Row();

		if let Err(Why) = Row.Validate() {
			dev_log!(
				"lifecycle",
				"warn: [HealthCheck] refusing invalid health record: {}",
				Why
			);

			return;
		}

		history.push(Row);

		// Trim history to retention limit
		if history.len() > self.config.HistoryRetention {
			history.remove(0);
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
			HealthCheckRecord::{
				HealthCheckRecordRow as HealthCheckRecord,
				RecordHealthCheckRecord as HealthCheckRecordBody,
			},
			HealthStatistics::HealthStatisticsRow as HealthStatistics,
			RecoveryAction::RecoveryActionRow as RecoveryAction,
			ServiceHealth::ServiceHealthRow as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
