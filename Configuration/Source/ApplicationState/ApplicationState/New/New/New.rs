//! # ApplicationState::ApplicationState::New::New::New: create a new ApplicationState instance

impl ApplicationStateApplicationState {
	/// Create a new ApplicationState instance
	pub async fn New(Configuration: Arc<AirConfig>) -> Result<Self> {
		let State = Self {
			ActiveRequest: Arc::new(BBTreeMap::new()),

			BackgroundTask: Arc::new(Mutex::new(Vec::new())),

			Configuration: Arc::new(RwLock::new(
				Configuration.as_ref().clone(),
			)),

			ConfigurationPath: Arc::new(RwLock::new(None)),

			ConfigurationUpdateLock: Arc::new(Mutex::new(())),

			BindAddress: Arc::new(RwLock::new(
				Configuration.as_ref().gRPC.BindAddress.clone(),
			)),

			CPULimitPercent: Arc::new(RwLock::new(None)),

			Connection: Arc::new(BBTreeMap::new()),

			DiskLimitMb: Arc::new(RwLock::new(None)),

			MemoryLimitMb: Arc::new(RwLock::new(None)),

			Metrics: Arc::new(RwLock::new(PerformanceMetrics {
				AverageResponseTime: 0.0,
				FailedRequest: 0,
				LastUpdated: Utility::CurrentTimestamp(),
				SuccessfulRequest: 0,
				TotalRequest: 0,
				UptimeSeconds: 0,
			})),

			Resources: Arc::new(RwLock::new(ResourceUsage {
				CPUUsagePercent: 0.0,
				DiskUsageMb: 0.0,
				LastUpdated: Utility::CurrentTimestamp(),
				MemoryUsageMb: 0.0,
				NetworkUsageMbps: 0.0,
			})),

			RestartNotify: Arc::new(Notify::new()),

			ServiceStatus: Arc::new(BBTreeMap::new()),
		};

		// Initialize service status
		State.InitializeServiceStatus().await?;

		Ok(State)
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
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
