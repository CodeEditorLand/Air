//! # ApplicationState::ApplicationState::New::New::RegisterConnection: register a new connection after validating its IDs and protocol version

impl ApplicationStateApplicationState {
	/// Register a new connection after validating its IDs and protocol version.
	///
	/// Enforces a limit of 10 Mountain connections per client.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty connection or client ID,
	/// protocol version 0 or a duplicate connection ID, and
	/// `AirError::ResourceLimit` when a Mountain client exceeds 10 connections.
	pub async fn RegisterConnection(
		&self,

		ConnectionID: String,

		ClientID: String,

		ClientVersion: String,

		ProtocolVersion: u32,

		ConnectionType: ConnectionType,
	) -> Result<()> {
		// Validate connection ID
		if ConnectionID.is_empty() {
			return Err(AirError::Configuration(
				"Connection ID cannot be empty".to_string(),
			));
		}

		// Validate client ID
		if ClientID.is_empty() {
			return Err(AirError::Configuration(
				"Client ID cannot be empty".to_string(),
			));
		}

		// Validate protocol version
		if ProtocolVersion == 0 {
			return Err(AirError::Configuration(
				"Protocol version must be greater than 0".to_string(),
			));
		}

		// Check for duplicate connections
		if self.Connection.contains_key(&ConnectionID) {
			return Err(AirError::Configuration(format!(
				"Connection {} already exists",
				ConnectionID
			)));
		}

		// Enforce the per-client connection limit for Mountain peers.
		if matches!(
			ConnectionType,
			ConnectionType::MountainMain | ConnectionType::MountainWorker
		) {
			// Check if client has too many connections
			let mut ClientConnCount = 0usize;

			let _ = self.Connection.scan::<String, ()>(.., |_, c| {
				if c.ClientID == ClientID
					&& matches!(
						c.ConnectionType,
						ConnectionType::MountainMain
							| ConnectionType::MountainWorker
					) {
					ClientConnCount += 1;
				}

				std::ops::ControlFlow::Continue(())
			});

			const MaxConnPerClient: usize = 10;

			if ClientConnCount >= MaxConnPerClient {
				return Err(AirError::ResourceLimit(format!(
					"Client {} exceeds maximum connection limit ({})",
					ClientID, MaxConnPerClient
				)));
			}
		}

		let _ = self.Connection.insert(
			ConnectionID.clone(),
			ConnectionInfo {
				ClientID: ClientID.clone(),
				ClientVersion,
				ConnectionID: ConnectionID.clone(),
				ConnectionType: ConnectionType.clone(),
				IsActive: true,
				LastHeartbeat: Utility::CurrentTimestamp(),
				ProtocolVersion,
			},
		);

		dev_log!(
			"lifecycle",
			"Connection registered: {} - {} ({:?})",
			ConnectionID,
			ClientID,
			ConnectionType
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
