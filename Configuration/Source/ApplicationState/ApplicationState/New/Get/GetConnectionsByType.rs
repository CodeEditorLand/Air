//! # ApplicationState::ApplicationState::New::Get::GetConnectionsByType: get connections by type, including inactive entries

impl ApplicationStateApplicationState {
	/// Get connections by type, including inactive entries.
	pub async fn GetConnectionsByType(
		&self,

		ConnectionType: ConnectionType,
	) -> Vec<ConnectionInfo> {
		self.Connection
			.range_cloned::<String, _>(..)
			.map(|(_, c)| c)
			.filter(|c| c.ConnectionType == ConnectionType)
			.collect()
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
