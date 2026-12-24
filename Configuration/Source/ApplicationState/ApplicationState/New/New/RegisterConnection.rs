impl Struct {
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

		ConnectionID:String,

		ClientID:String,

		ClientVersion:String,

		ProtocolVersion:u32,

		ConnectionType:ConnectionType,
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

			const MaxConnPerClient:usize = 10;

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
				ClientID:ClientID.clone(),
				ClientVersion,
				ConnectionID:ConnectionID.clone(),
				ConnectionType:ConnectionType.clone(),
				IsActive:true,
				LastHeartbeat:Utility::CurrentTimestamp(),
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
