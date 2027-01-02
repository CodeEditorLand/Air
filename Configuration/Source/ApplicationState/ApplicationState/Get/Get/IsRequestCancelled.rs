//! # ApplicationState::ApplicationState::Get::Get::IsRequestCancelled: check if a request is cancelled

impl ApplicationStateApplicationState {
	/// Check if a request is cancelled
	pub async fn IsRequestCancelled(&self, RequestID: &str) -> bool {
		self.ActiveRequest
			.read(RequestID, |_, Request| {
				matches!(Request.Body.Status, RequestState::Cancelled)
			})
			.unwrap_or(false)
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
