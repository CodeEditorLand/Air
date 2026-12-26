impl Struct {

	/// Load a plugin: no-op unless the state is `Unloaded`; otherwise await
	/// `OnLoad` under `StartupTimeout` and set `Loaded` with `LoadedAt`, or
	/// `Error` with the message on failure.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, or the
	/// hook's own error when `OnLoad` fails.
	pub async fn load(&self, plugin_id:&str) -> Result<()> {
		let (CurrentState, plugin) = self
			.plugins
			.read(plugin_id, |_, registry| {
				(registry.state, registry.plugin.clone())
			})
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", plugin_id))
			})?;

		if CurrentState != PluginState::Unloaded {
			dev_log!(
				"extensions",

				"[PluginManager] Plugin {} already loaded",

				plugin_id
			);

			return Ok(());
		}

		match tokio::time::timeout(self.StartupTimeout, plugin.OnLoad()).await {
			Ok(Ok(())) => {
				self.plugins.update(plugin_id, |_, registry| {
					registry.state = PluginState::Loaded;

					registry.LoadedAt = Some(Utc::now());

					registry.error = None;
				});

				dev_log!(
					"extensions",

					"[PluginManager] Plugin loaded: {}",

					plugin_id
				);

				Ok(())
			},

			Ok(Err(e)) => {
				self.plugins.update(plugin_id, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(e.to_string());
				});

				dev_log!(
					"extensions",

					"error: [PluginManager] Plugin load failed: {}: {}",

					plugin_id,

					e
				);

				Err(e)
			},

			Err(_) => {
				self.plugins.update(plugin_id, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(format!(
						"Load timeout after {:?}",

						self.StartupTimeout
					));
				});

				dev_log!(
					"extensions",

					"error: [PluginManager] Plugin load timeout: {}",

					plugin_id
				);

				Err(AirError::Plugin(format!(
					"Plugin {} load timeout",

					plugin_id
				)))
			},
		}
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use chrono::Utc;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::Trait as Plugin,
			PluginManifest::Struct as PluginManifest,
			PluginMetadata::Struct as PluginMetadata,
			PluginPermission::Enum as PluginPermission,
		},
		Model::{
			PluginInfo::Struct as PluginInfo,
			PluginMessage::Struct as PluginMessage,
			PluginRegistry::Struct as PluginRegistry,
			PluginState::Enum as PluginState,
			PluginValidationResult::Enum as PluginValidationResult,
		},
		Runtime::{
			APIVersion::{
				APIVersion::Struct as APIVersion,
				APIVersionManager::Struct as APIVersionManager,
			},
			PluginLoader::PluginLoader::Struct as PluginLoader,
			PluginManager::Struct,
			PluginSandboxConfig::Struct as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
