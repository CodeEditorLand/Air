impl Struct {

	/// Stop the plugin, remove it from the registry, then await `OnUnload`
	/// under `OperationTimeout`; the entry stays removed even when the hook
	/// fails or times out.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, the error
	/// from `stop`, or the hook's own error when `OnUnload` fails.
	pub async fn unload(&self, plugin_id:&str) -> Result<()> {
		// First stop the plugin
		self.stop(plugin_id).await?;

		let plugin = self
			.plugins
			.read(plugin_id, |_, registry| registry.plugin.clone())
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", plugin_id))
			})?;

		self.plugins.remove(plugin_id);

		match tokio::time::timeout(self.OperationTimeout, plugin.OnUnload())
			.await
		{
			Ok(Ok(())) => {
				dev_log!(
					"extensions",

					"[PluginManager] Plugin unloaded: {}",

					plugin_id
				);

				Ok(())
			},

			Ok(Err(e)) => {
				// Plugin is removed from registry even if unload fails
				dev_log!(
					"extensions",

					"error: [PluginManager] Plugin unload error: {}: {}",

					plugin_id,

					e
				);

				Err(e)
			},

			Err(_) => {
				// Plugin is removed from registry even if timeout occurs
				dev_log!(
					"extensions",

					"warn: [PluginManager] Plugin unload timeout: {}",

					plugin_id
				);

				Err(AirError::Plugin(format!(
					"Plugin {} unload timeout",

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
