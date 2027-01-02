//! # ApplicationState::ApplicationState::Update::Set::CheckResourceLimits: check whether the stored resource caps are exceeded by the last sampled resource usage

impl ApplicationStateApplicationState {
	/// Check whether the stored resource caps are exceeded by the last sampled
	/// resource usage.
	///
	/// Returns `Ok(true)` when any stored cap is exceeded and `Ok(false)` when
	/// all caps are absent or satisfied.
	pub async fn CheckResourceLimits(&self) -> Result<bool> {
		let Resources = self.Resources.read().await.clone();

		if let Some(Limit) = *self.MemoryLimitMb.read().await {
			if Resources.MemoryUsageMb > Limit as f64 {
				return Ok(true);
			}
		}

		if let Some(Limit) = *self.CPULimitPercent.read().await {
			if Resources.CPUUsagePercent > Limit {
				return Ok(true);
			}
		}

		if let Some(Limit) = *self.DiskLimitMb.read().await {
			if Resources.DiskUsageMb > Limit as f64 {
				return Ok(true);
			}
		}

		Ok(false)
	}
}

use std::sync::Arc;

use tokio::sync::{Mutex, Notify, RwLock};
use systemstat::{Platform, System};

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::ApplicationStateApplicationState,
		ConnectionHealthReport::ApplicationStateConnectionHealthReport as ConnectionHealthReport,
		ConnectionInfo::ApplicationStateConnectionInfo as ConnectionInfo,
		ConnectionType::ApplicationStateConnectionType as ConnectionType,
		PerformanceMetrics::ApplicationStatePerformanceMetrics as PerformanceMetrics,
		RequestState::ApplicationStateRequestState as RequestState,
		RequestStatus::ApplicationStateRequestStatus as RequestStatus,
		ResourceUsage::ApplicationStateResourceUsage as ResourceUsage,
		ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
	},
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		ConfigurationManager,
	},
	Result,
	Utility,
	dev_log,
};
