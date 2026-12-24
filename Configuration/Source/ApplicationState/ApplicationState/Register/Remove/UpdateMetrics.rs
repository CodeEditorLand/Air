impl Struct {
	/// Update request counters and the exponential-moving-average response
	/// time.
	pub async fn UpdateMetrics(
		&self,

		Success:bool,

		ResponseTime:u64,
	) -> Result<()> {
		let mut Metrics = self.Metrics.write().await;

		Metrics.TotalRequest += 1;

		if Success {
			Metrics.SuccessfulRequest += 1;
		} else {
			Metrics.FailedRequest += 1;
		}

		// Update average response time using exponential moving average
		// Smoothing factor
		let Alpha = 0.1;

		Metrics.AverageResponseTime = Alpha * (ResponseTime as f64)
			+ (1.0 - Alpha) * Metrics.AverageResponseTime;

		Metrics.LastUpdated = Utility::CurrentTimestamp();

		Ok(())
	}
}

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
