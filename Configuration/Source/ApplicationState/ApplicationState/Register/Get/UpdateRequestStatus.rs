impl Struct {

	/// Update a request's state and optional progress.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty request ID or a progress
	/// value outside `0.0..=1.0`, and `AirError::Internal` for an unknown
	/// request ID.
	pub async fn UpdateRequestStatus(
		&self,

		RequestID:&str,

		Status:RequestState,

		Progress:Option<f32>,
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
				Request.Status = Status;

				Request.Progress = Progress;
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use tokio::sync::{Mutex, Notify, RwLock};

use systemstat::{Platform, System};

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::Struct,
		ConnectionHealthReport::Struct as ConnectionHealthReport,
		ConnectionInfo::Struct as ConnectionInfo,
		ConnectionType::Enum as ConnectionType,
		PerformanceMetrics::Struct as PerformanceMetrics,
		RequestState::Enum as RequestState,
		RequestStatus::Struct as RequestStatus,
		ResourceUsage::Struct as ResourceUsage,
		ServiceStatus::Enum as ServiceStatus,
	},
	Configuration::{
		AirConfiguration::Struct as AirConfig,
		ConfigurationManager,
	},
	Result,
	Utility,
	dev_log,
};
