impl Struct {
	/// Append a record with the current timestamp and drop the oldest entry
	/// when the list exceeds `HistoryRetention`.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn RecordHealthCheck(
		&self,

		ServiceName:&str,

		status:HealthStatus,

		ResponseTime:u64,

		ErrorMessage:&Option<String>,
	) {
		let mut history = self.HealthHistory.write().await;

		history.push(HealthCheckRecord {
			ErrorMessage:ErrorMessage.clone(),

			ResponseTimeMs:Some(ResponseTime),

			ServiceName:ServiceName.to_string(),

			Status:status,

			Timestamp:Utility::CurrentTimestamp(),
		});

		// Trim history to retention limit
		if history.len() > self.config.HistoryRetention {
			history.remove(0);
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
