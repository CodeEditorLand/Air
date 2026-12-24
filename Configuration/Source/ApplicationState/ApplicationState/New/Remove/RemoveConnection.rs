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
