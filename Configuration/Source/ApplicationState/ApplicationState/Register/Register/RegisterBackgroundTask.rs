//! # ApplicationState::ApplicationState::Register::Register::RegisterBackgroundTask: push a background task handle into the tracked task list

impl ApplicationStateApplicationState {
	/// Register background task with tracking
	pub async fn RegisterBackgroundTask(
		&self,

		TaskItem: tokio::task::JoinHandle<()>,
	) -> Result<()> {
		let mut BackgroundTask = self.BackgroundTask.lock().await;

		BackgroundTask.push(TaskItem);

		dev_log!(
			"lifecycle",
			"Background task registered. Total tasks: {}",
			BackgroundTask.len()
		);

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
