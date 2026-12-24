use std::{collections::HashMap, sync::Arc};
use bbtree::BBTreeMap;
use tokio::sync::{Mutex, Notify, RwLock};
use systemstat::{Platform, System};
use crate::AirError;
use crate::ApplicationState::ConnectionHealthReport::Struct as ConnectionHealthReport;
use crate::ApplicationState::ConnectionInfo::Struct as ConnectionInfo;
use crate::ApplicationState::ConnectionType::Enum as ConnectionType;
use crate::ApplicationState::PerformanceMetrics::Struct as PerformanceMetrics;
use crate::ApplicationState::RequestState::Enum as RequestState;
use crate::ApplicationState::RequestStatus::Struct as RequestStatus;
use crate::ApplicationState::ResourceUsage::Struct as ResourceUsage;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Configuration::AirConfiguration::Struct as AirConfig;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::ApplicationState::ApplicationState::Struct;

impl Struct {
	/// Check whether the stored resource caps are exceeded by the last sampled
	/// resource usage.
	///
	/// Returns `Ok(true)` when any stored cap is exceeded and `Ok(false)` when
	/// all caps are absent or satisfied.
	pub async fn CheckResourceLimits(&self) -> Result<bool> {
		let Resources = self.Resources.read().await.clone();

		let MemoryLimitMb = *self.MemoryLimitMb.read().await;

		if let Some(Limit) = MemoryLimitMb {
			if Resources.MemoryUsageMb > Limit as f64 {
				return Ok(true);
			}
		}

		let CPULimitPercent = *self.CPULimitPercent.read().await;

		if let Some(Limit) = CPULimitPercent {
			if Resources.CPUUsagePercent > Limit {
				return Ok(true);
			}
		}

		let DiskLimitMb = *self.DiskLimitMb.read().await;

		if let Some(Limit) = DiskLimitMb {
			if Resources.DiskUsageMb > Limit as f64 {
				return Ok(true);
			}
		}

		Ok(false)
	}
}
