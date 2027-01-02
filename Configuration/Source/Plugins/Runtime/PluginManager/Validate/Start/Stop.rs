//! # LibraryAir::Plugins::Runtime::PluginManager::Validate::Start::Stop: stop a plugin: no-op unless `Running`; set `Stopping`, await `OnStop` under `OperationTimeout`, then set `Loaded` with `StartedAt` cleared or `Error`

impl RuntimePluginManager {
	/// Stop a plugin: no-op unless `Running`; otherwise set `Stopping`, await
	/// `OnStop` under `OperationTimeout`, and set `Loaded` with `StartedAt`
	/// cleared on success or `Error` with the message on failure.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, or the
	/// hook's own error when `OnStop` fails.
	pub async fn stop(&self, PluginID: &str) -> Result<()> {
		let (CurrentState, plugin) = self
			.plugins
			.read(PluginID, |_, registry| {
				(registry.state, registry.plugin.clone())
			})
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", PluginID))
			})?;

		if CurrentState != PluginState::Running {
			dev_log!(
				"extensions",
				"[PluginManager] Plugin {} not running",
				PluginID
			);

			return Ok(());
		}

		self.plugins.update(PluginID, |_, registry| {
			registry.state = PluginState::Stopping;
		});

		match tokio::time::timeout(self.OperationTimeout, plugin.OnStop()).await
		{
			Ok(Ok(())) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Loaded;

					registry.StartedAt = None;
				});

				dev_log!(
					"extensions",
					"[PluginManager] Plugin stopped: {}",
					PluginID
				);

				Ok(())
			},

			Ok(Err(e)) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(e.to_string());
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin stop failed: {}: {}",
					PluginID,
					e
				);

				Err(e)
			},

			Err(_) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(format!(
						"Stop timeout after {:?}",
						self.OperationTimeout
					));
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin stop timeout: {}",
					PluginID
				);

				Err(AirError::Plugin(format!(
					"Plugin {} stop timeout",
					PluginID
				)))
			},
		}
	}
}

use std::{sync::Arc, time::Duration};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::ContractPlugin as Plugin,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
			PluginPermission::ContractPluginPermission as PluginPermission,
		},
		Model::{
			PluginInfo::ModelPluginInfo as PluginInfo,
			PluginMessage::ModelPluginMessage as PluginMessage,
			PluginRegistry::ModelPluginRegistry as PluginRegistry,
			PluginState::ModelPluginState as PluginState,
			PluginValidationResult::ModelPluginValidationResult as PluginValidationResult,
		},
		Runtime::{
			APIVersion::{
				APIVersion::APIVersionAPIVersion as APIVersion,
				APIVersionManager::APIVersionAPIVersionManager as APIVersionManager,
			},
			PluginLoader::PluginLoader::PluginLoaderPluginLoader as PluginLoader,
			PluginManager::RuntimePluginManager,
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
