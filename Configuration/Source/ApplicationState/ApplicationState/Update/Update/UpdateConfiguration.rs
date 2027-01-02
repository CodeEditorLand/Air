//! # ApplicationState::ApplicationState::Update::Update::UpdateConfiguration: apply a configuration section update

impl ApplicationStateApplicationState {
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

		Section: String,

		Updates: BBTreeMap<String, String>,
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

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;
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
		ConfigurationManager::{
			ImportFromJSON::Fn as ImportFromJSON,
			New::Fn as New,
		},
	},
	Result,
	Utility,
	dev_log,
};
