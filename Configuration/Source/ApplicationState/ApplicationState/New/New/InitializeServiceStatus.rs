//! # ApplicationState::ApplicationState::New::New::InitializeServiceStatus: initialize service status tracking

impl ApplicationStateApplicationState {
	/// Initialize service status tracking
	pub async fn InitializeServiceStatus(&self) -> Result<()> {
		for Name in [
			"authentication",
			"updates",
			"downloader",
			"indexing",
			"grpc",
			"connections",
		] {
			let _ = self
				.ServiceStatus
				.insert(Name.to_string(), ServiceStatus::Starting);
		}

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
