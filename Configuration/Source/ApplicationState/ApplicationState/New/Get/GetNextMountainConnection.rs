impl Struct {

	/// Get the first active Mountain connection.
	///
	/// Returns the first matching entry rather than a round-robin choice.
	///
	/// # Errors
	///
	/// Returns `AirError::ServiceUnavailable` when no active Mountain
	/// connection exists.
	pub async fn GetNextMountainConnection(&self) -> Result<ConnectionInfo> {
		let MountainConnection:Vec<ConnectionInfo> = self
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
