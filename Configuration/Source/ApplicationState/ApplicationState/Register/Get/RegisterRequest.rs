//! # ApplicationState::ApplicationState::Register::Get::RegisterRequest: register a new request in `Pending` state after validating its IDs

impl ApplicationStateApplicationState {
	/// Register a new request in `Pending` state after validating its IDs.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty request ID or service
	/// name, or a duplicate request ID.
	pub async fn RegisterRequest(
		&self,

		RequestID: String,

		Service: String,
	) -> Result<()> {
		if RequestID.is_empty() {
			return Err(AirError::Configuration(
				"Request ID cannot be empty".to_string(),
			));
		}

		if Service.is_empty() {
			return Err(AirError::Configuration(
				"Service name cannot be empty".to_string(),
			));
		}

		// Check for duplicate request IDs
		if self.ActiveRequest.contains_key(&RequestID) {
			return Err(AirError::Configuration(format!(
				"Request {} already exists",
				RequestID
			)));
		}

		let _ = self.ActiveRequest.insert(
			RequestID.clone(),
			RequestStatusRow::From_Body(
				RequestID.clone(),
				RequestStatusBody {
					Progress: None,
					RequestID: RequestID.clone(),
					Service,
					StartedAt: Utility::CurrentTimestamp(),
					Status: RequestState::Pending,
				},
			),
		);

		dev_log!("lifecycle", "Request registered: {}", RequestID);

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
		RequestStatus::{
			ApplicationStateRequestStatus as RequestStatusBody,
			RequestStatusRow,
		},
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
