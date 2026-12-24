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
	/// Update a connection heartbeat and log a warning for gaps over 120 s.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty connection ID and
	/// `AirError::Internal` when the connection is unknown.
	pub async fn UpdateHeartbeat(&self, ConnectionID:&str) -> Result<()> {
		if ConnectionID.is_empty() {
			return Err(AirError::Configuration(
				"Connection ID cannot be empty".to_string(),
			));
		}

		let CurrentTime = Utility::CurrentTimestamp();

		// 2 minutes
		const MaxHeartbeatInterval:u64 = 120000;

		let mut ClientID = String::new();

		if self
			.Connection
			.update(ConnectionID, |_, Connection| {
				ClientID = Connection.ClientID.clone();

				// Validate heartbeat timing
				if CurrentTime - Connection.LastHeartbeat > MaxHeartbeatInterval
				{
					dev_log!(
						"lifecycle",
						"warn: Long heartbeat interval for connection {}: {}ms",
						ConnectionID,
						CurrentTime - Connection.LastHeartbeat
					);
				}

				Connection.LastHeartbeat = CurrentTime;

				Connection.IsActive = true;
			})
			.is_none()
		{
			return Err(AirError::Internal(format!(
				"Connection {} not found",
				ConnectionID
			)));
		}

		dev_log!(
			"lifecycle",
			"Heartbeat updated for connection: {} (client: {})",
			ConnectionID,
			ClientID
		);

		Ok(())
	}
}
