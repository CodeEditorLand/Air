impl Struct {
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
