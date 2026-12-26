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
