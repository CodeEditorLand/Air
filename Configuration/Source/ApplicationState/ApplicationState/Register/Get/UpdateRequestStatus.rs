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
