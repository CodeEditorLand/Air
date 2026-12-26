impl Struct {

	/// Register a new request in `Pending` state after validating its IDs.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty request ID or service
	/// name, or a duplicate request ID.
	pub async fn RegisterRequest(
		&self,

		RequestID:String,

		Service:String,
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

			RequestStatus {
				Progress:None,
				RequestID:RequestID.clone(),
				Service,
				StartedAt:Utility::CurrentTimestamp(),
				Status:RequestState::Pending,
			},
		);

		dev_log!("lifecycle", "Request registered: {}", RequestID);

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
