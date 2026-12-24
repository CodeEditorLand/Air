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
