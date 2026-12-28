impl Struct {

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use tokio::sync::{Mutex, Notify, RwLock};

use systemstat::{Platform, System};

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::Struct,
		ConnectionHealthReport::Struct as ConnectionHealthReport,
		ConnectionInfo::Struct as ConnectionInfo,
		ConnectionType::Enum as ConnectionType,
		PerformanceMetrics::Struct as PerformanceMetrics,
		RequestState::Enum as RequestState,
		RequestStatus::Struct as RequestStatus,
		ResourceUsage::Struct as ResourceUsage,
		ServiceStatus::Enum as ServiceStatus,
	},
	Configuration::{
		AirConfiguration::Struct as AirConfig,
		ConfigurationManager,
	},
	Result,
	Utility,
	dev_log,
};
