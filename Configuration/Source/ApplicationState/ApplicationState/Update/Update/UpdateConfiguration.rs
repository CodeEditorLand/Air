impl Struct {
	/// Apply a configuration section update.
	///
	/// The updates are applied to a copy of the live configuration, validated
	/// through `ConfigurationManager::ImportFromJSON`, persisted with
	/// `ConfigurationManager::SaveConfiguration` and then swapped into the live
	/// configuration.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty section, empty updates
	/// or an unknown section name, an unknown key, a value that does not parse
	/// as the key's type, a configuration that fails validation, or a
	/// persistence failure.
	pub async fn UpdateConfiguration(
		&self,

		Section:String,

		Updates:std::collections::HashMap<String, String>,
	) -> Result<()> {
		dev_log!(
			"lifecycle",
			"[ApplicationState] Updating configuration section: {}",
			Section
		);

		// Validate section
		if Section.is_empty() {
			return Err(AirError::Configuration(
				"Configuration section cannot be empty".to_string(),
			));
		}

		// Validate updates
		if Updates.is_empty() {
			return Err(AirError::Configuration(
				"Configuration updates cannot be empty".to_string(),
			));
		}

		if ![
			"grpc",
			"authentication",
			"updates",
			"downloader",
			"indexing",
			"logging",
			"performance",
		]
		.contains(&Section.as_str())
		{
			return Err(AirError::Configuration(format!(
				"Unknown configuration section: {}",
				Section
			)));
		}

		let _UpdateGuard = self.ConfigurationUpdateLock.lock().await;

		let mut Config = (*self.GetConfiguration().await).clone();

		Self::ApplyConfigurationUpdates(&mut Config, &Section, &Updates)?;

		let JSON = serde_json::to_string(&Config).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize configuration for validation: {}",
				e
			))
		})?;

		let Validated = ImportFromJSON(&JSON)?;

		let ConfigPath = self
			.ConfigurationPath
			.read()
			.await
			.clone()
			.filter(|Path| !Path.is_empty());

		let Manager = New(ConfigPath)?;

		Manager.SaveConfiguration(&Validated).await?;

		*self.Configuration.write().await = Validated;

		dev_log!(
			"lifecycle",
			"Configuration section '{}' updated with {} key(s)",
			Section,
			Updates.len()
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
use crate::Configuration::ConfigurationManager::ImportFromJSON::Fn as ImportFromJSON;
use crate::Configuration::ConfigurationManager::New::Fn as New;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::ApplicationState::ApplicationState::Struct;
