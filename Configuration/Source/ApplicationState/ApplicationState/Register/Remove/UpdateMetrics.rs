//! # ApplicationState::ApplicationState::Register::Remove::UpdateMetrics: update request counters and the exponential-moving-average response time

impl ApplicationStateApplicationState {
	/// Update request counters and the exponential-moving-average response
	/// time.
	pub async fn UpdateMetrics(
		&self,

		Success: bool,

		ResponseTime: u64,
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
