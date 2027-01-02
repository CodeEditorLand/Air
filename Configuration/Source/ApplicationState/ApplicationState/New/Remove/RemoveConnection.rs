//! # ApplicationState::ApplicationState::New::Remove::RemoveConnection: remove a connection and log the removal

impl ApplicationStateApplicationState {
	/// Remove a connection and log the removal.
	///
	/// An unknown connection ID logs a warning and still returns `Ok(())`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty connection ID.
	pub async fn RemoveConnection(&self, ConnectionID: &str) -> Result<()> {
		if ConnectionID.is_empty() {
			return Err(AirError::Configuration(
				"Connection ID cannot be empty".to_string(),
			));
		}

		match self.Connection.remove(ConnectionID) {
			Some(Connection) => {
				dev_log!(
					"lifecycle",
					"Connection removed: {} (client: {}, type: {:?})",
					ConnectionID,
					Connection.ClientID,
					Connection.ConnectionType
				);

				// ConnectionInfo holds only plain data; dropping the map
				// entry is the cleanup.
			},

			None => {
				dev_log!(
					"lifecycle",
					"warn: Attempted to remove non-existent connection: {}",
					ConnectionID
				);
			},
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
