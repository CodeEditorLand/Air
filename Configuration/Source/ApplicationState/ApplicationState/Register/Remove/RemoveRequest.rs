//! # ApplicationState::ApplicationState::Register::Remove::RemoveRequest: remove a tracked request

impl ApplicationStateApplicationState {
	/// Remove a tracked request.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty request ID.
	pub async fn RemoveRequest(&self, RequestID: &str) -> Result<()> {
		if RequestID.is_empty() {
			return Err(AirError::Configuration(
				"Request ID cannot be empty".to_string(),
			));
		}

		if self.ActiveRequest.remove(RequestID).is_some() {
			dev_log!("lifecycle", "Request removed: {}", RequestID);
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
