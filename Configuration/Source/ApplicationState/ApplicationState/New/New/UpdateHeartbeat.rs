//! # ApplicationState::ApplicationState::New::New::UpdateHeartbeat: update a connection heartbeat and log a warning for gaps over 120 s

impl ApplicationStateApplicationState {
	/// Update a connection heartbeat and log a warning for gaps over 120 s.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty connection ID and
	/// `AirError::Internal` when the connection is unknown.
	pub async fn UpdateHeartbeat(&self, ConnectionID: &str) -> Result<()> {
		if ConnectionID.is_empty() {
			return Err(AirError::Configuration(
				"Connection ID cannot be empty".to_string(),
			));
		}

		let CurrentTime = Utility::CurrentTimestamp();

		// 2 minutes
		const MaxHeartbeatInterval: u64 = 120000;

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
