//! # ApplicationState::ApplicationState::New::Get::GetNextMountainConnection: get the first active Mountain connection

impl ApplicationStateApplicationState {
	/// Get the first active Mountain connection.
	///
	/// Returns the first matching entry rather than a round-robin choice.
	///
	/// # Errors
	///
	/// Returns `AirError::ServiceUnavailable` when no active Mountain
	/// connection exists.
	pub async fn GetNextMountainConnection(&self) -> Result<ConnectionInfo> {
		let MountainConnection: Vec<ConnectionInfo> = self
			.Connection
			.range_cloned::<String, _>(..)
			.map(|(_, c)| c)
			.filter(|c| {
				matches!(
					c.ConnectionType,
					ConnectionType::MountainMain
						| ConnectionType::MountainWorker
				) && c.IsActive
			})
			.collect();

		if MountainConnection.is_empty() {
			return Err(AirError::ServiceUnavailable(
				"No active Mountain connections available".to_string(),
			));
		}

		// Selects the first active Mountain connection; no round-robin state
		// is kept. Load, latency, health and least-busy strategies are not
		// implemented.
		let Selected = MountainConnection[0].clone();

		Ok(Selected)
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
