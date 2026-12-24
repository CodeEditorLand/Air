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
