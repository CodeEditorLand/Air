impl Struct {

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

		NewConfig:AirConfig,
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
		ConfigurationManager::ImportFromJSON::Fn as ImportFromJSON,
	},
	Result,
	Utility,
	dev_log,
};
