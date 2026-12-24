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
use crate::Configuration::ConfigurationManager::ImportFromJSON::Fn as ImportFromJSON;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::ApplicationState::ApplicationState::Struct;
