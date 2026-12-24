impl Struct {
	/// Insert `ServiceName` as `Unknown` at `CheckLevel` with failure count 0
	/// and no recorded time.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn RegisterService(
		&self,

		ServiceName:String,

		CheckLevel:HealthCheckLevel,
	) -> Result<()> {
		let _ = self.ServiceHealth.insert(
			ServiceName.clone(),
			ServiceHealth {
				CheckLevel:CheckLevel.clone(),
				ErrorMessage:None,
				FailureCount:0,
				LastCheck:0,
				LastSuccess:None,
				ResponseTimeMs:None,
				ServiceName:ServiceName.clone(),
				Status:HealthStatus::Unknown,
			},
		);

		dev_log!(
			"lifecycle",
			"[HealthCheck] Registered service for monitoring: {} ({:?})",
			ServiceName,
			CheckLevel
		);

		Ok(())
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
