impl ManagerHealthCheckManager {
	/// Create a manager with empty maps and history and `config` (or
	/// `HealthCheckConfig::default()` when `None`).
	pub fn new(config:Option<HealthCheckConfig>) -> Self {
		Self {
			HealthHistory:Arc::new(RwLock::new(Vec::new())),

			RecoveryActions:Arc::new(BBTreeMap::new()),

			ServiceHealth:Arc::new(BBTreeMap::new()),

			config:A!(config |> Default),

			State:OnceLock::new(),
		}
	}
}

use std::sync::{Arc, OnceLock};

use bbtree::BBTreeMap;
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
