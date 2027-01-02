//! # LibraryAir::Plugins::Runtime::PluginManager::Validate::Start::Start: start a plugin: no-op when already `Running`; otherwise set `Starting`, await `OnStart`, then set `Running` with `StartedAt` on success or `Error` with the message on failure

impl RuntimePluginManager {
	/// Start a plugin: no-op when already `Running`; otherwise set `Starting`,
	/// await `OnStart` under `StartupTimeout`, and set `Running` with
	/// `StartedAt` on success or `Error` with the message on failure.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, or the
	/// hook's own error when `OnStart` fails.
	pub async fn start(&self, PluginID: &str) -> Result<()> {
		let (CurrentState, SandboxEnabled, plugin) = self
			.plugins
			.read(PluginID, |_, registry| {
				(
					registry.state,
					registry.sandbox.enabled,
					registry.plugin.clone(),
				)
			})
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", PluginID))
			})?;

		if CurrentState == PluginState::Running {
			dev_log!(
				"extensions",
				"[PluginManager] Plugin {} already running",
				PluginID
			);

			return Ok(());
		}

		self.plugins.update(PluginID, |_, registry| {
			registry.state = PluginState::Starting;
		});

		// Log the sandbox mode; enforcement happens when the loader spawns
		// the plugin's main process.
		if self.EnableSandbox && SandboxEnabled {
			dev_log!(
				"extensions",
				"[PluginManager] Starting plugin {} with sandbox enabled \
				 (OS limits applied on spawn)",
				PluginID
			);
		}

		match tokio::time::timeout(self.StartupTimeout, plugin.OnStart()).await
		{
			Ok(Ok(())) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Running;

					registry.StartedAt = Some(Utc::now());

					registry.error = None;
				});

				dev_log!(
					"extensions",
					"[PluginManager] Plugin started: {}",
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
					"error: [PluginManager] Plugin start failed: {}: {}",
					PluginID,
					e
				);

				Err(e)
			},

			Err(_) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(format!(
						"Startup timeout after {:?}",
						self.StartupTimeout
					));
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin start timeout: {}",
					PluginID
				);

				Err(AirError::Plugin(format!(
					"Plugin {} startup timeout",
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
