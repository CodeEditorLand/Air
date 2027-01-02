//! # ApplicationState::ApplicationState::Update::Update::ReplaceConfiguration: swap in a configuration that the hot-reload manager already read from disk

impl ApplicationStateApplicationState {
	/// Swap in a configuration that the hot-reload manager already read from
	/// disk.
	///
	/// The configuration is validated through
	/// `ConfigurationManager::ImportFromJSON`; the file is not written again
	/// because the hot-reload manager observed the change on disk.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation or validation
	/// fails.
	pub async fn ReplaceConfiguration(
		&self,

		NewConfig: AirConfig,
	) -> Result<()> {
		let _UpdateGuard = self.ConfigurationUpdateLock.lock().await;

		let JSON = serde_json::to_string(&NewConfig).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize reloaded configuration: {}",
				e
			))
		})?;

		let Validated = ImportFromJSON(&JSON)?;

		*self.Configuration.write().await = Validated;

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
		ConfigurationManager::ImportFromJSON::Fn as ImportFromJSON,
	},
	Result,
	Utility,
	dev_log,
};
