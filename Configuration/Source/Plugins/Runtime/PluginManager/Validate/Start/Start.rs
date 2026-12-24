use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use crate::AirError;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
use crate::Plugins::Runtime::APIVersion::APIVersionManager::Struct as APIVersionManager;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Model::PluginInfo::Struct as PluginInfo;
use crate::Plugins::Runtime::PluginLoader::PluginLoader::Struct as PluginLoader;
use crate::Plugins::Contract::PluginManifest::Struct as PluginManifest;
use crate::Plugins::Model::PluginMessage::Struct as PluginMessage;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Contract::PluginPermission::Enum as PluginPermission;
use crate::Plugins::Model::PluginRegistry::Struct as PluginRegistry;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Plugins::Model::PluginState::Enum as PluginState;
use crate::Plugins::Model::PluginValidationResult::Enum as PluginValidationResult;
use crate::Result;
use crate::dev_log;
use crate::Plugins::Runtime::PluginManager::Struct;

impl Struct {
	/// Start a plugin: no-op when already `Running`; otherwise set `Starting`,
	/// await `OnStart` under `StartupTimeout`, and set `Running` with
	/// `StartedAt` on success or `Error` with the message on failure.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, or the
	/// hook's own error when `OnStart` fails.
	pub async fn start(&self, PluginID:&str) -> Result<()> {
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

		// Log the advisory sandbox mode; no isolation is applied.
		if self.EnableSandbox && SandboxEnabled {
			dev_log!(
				"extensions",
				"[PluginManager] Starting plugin {} with advisory sandbox \
				 config (no OS-level isolation is applied)",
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
