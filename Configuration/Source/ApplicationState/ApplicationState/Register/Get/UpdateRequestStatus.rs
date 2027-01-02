//! # ApplicationState::ApplicationState::Register::Get::UpdateRequestStatus: update a request's state and optional progress

impl ApplicationStateApplicationState {
	/// Update a request's state and optional progress.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty request ID or a progress
	/// value outside `0.0..=1.0`, and `AirError::Internal` for an unknown
	/// request ID.
	pub async fn UpdateRequestStatus(
		&self,

		RequestID: &str,

		Status: RequestState,

		Progress: Option<f32>,
	) -> Result<()> {
		if RequestID.is_empty() {
			return Err(AirError::Configuration(
				"Request ID cannot be empty".to_string(),
			));
		}

		// Validate progress value
		match Progress {
			Some(p) => {
				let Invalid = AirError::Configuration(
					"Progress must be between 0.0 and 1.0".to_string(),
				);

				A!(Guard((0.0..=1.0).contains(&p), Invalid));
			},

			None => {},
		}

		if self
			.ActiveRequest
			.update(RequestID, |_, Request| {
				Request.Body.Status = Status;

				Request.Body.Progress = Progress;
			})
			.is_none()
		{
			return Err(AirError::Internal(format!(
				"Request {} not found",
				RequestID
			)));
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
