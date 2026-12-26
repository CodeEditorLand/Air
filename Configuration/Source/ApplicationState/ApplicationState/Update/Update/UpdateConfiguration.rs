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

		New(self
			.ConfigurationPath
			.read()
			.await
			.clone()
			.filter(|Path| !Path.is_empty()))?
		.SaveConfiguration(&Validated)
		.await?;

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
		ConfigurationManager::{
			ImportFromJSON::Fn as ImportFromJSON,
			New::Fn as New,
		},
	},
	Result,
	Utility,
	dev_log,
};
