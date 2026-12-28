impl Struct {

	/// Remove a connection and log the removal.
	///
	/// An unknown connection ID logs a warning and still returns `Ok(())`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty connection ID.
	pub async fn RemoveConnection(&self, ConnectionID:&str) -> Result<()> {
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
