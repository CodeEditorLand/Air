impl Struct {

	/// Return history records newest first, filtered to `service_name` when
	/// given and truncated to `limit` when given.
	pub async fn GetHealthHistory(
		&self,

		service_name:Option<&str>,

		limit:Option<usize>,
	) -> Vec<HealthCheckRecord> {
		let History = self.HealthHistory.read().await;

		let mut FilteredHistory:Vec<HealthCheckRecord> = match service_name {
			Some(service) => {
				History
					.iter()
					.filter(|Record| Record.ServiceName == service)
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
