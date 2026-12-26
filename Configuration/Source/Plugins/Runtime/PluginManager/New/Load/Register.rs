impl Struct {
	/// Register a plugin: validate metadata, Air version, API version and
	/// dependencies, await `OnLoad` under `StartupTimeout`, and store it as
	/// `Loaded`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when a check fails, or the hook's own error
	/// when `OnLoad` fails or times out.
	pub async fn register(&self, plugin:Arc<Box<dyn Plugin>>) -> Result<()> {
		let metadata = plugin.metadata();

		dev_log!(
			"extensions",
			"[PluginManager] Registering plugin: {} v{}",
			metadata.name,
			metadata.version
		);

		// Validate plugin metadata
		self.ValidatePluginMetadata(metadata)?;

		// Check Air version compatibility
		self.CheckAirVersionCompatibility(metadata)?;

		// Check API version compatibility
		self.CheckAPIVersionCompatibility(metadata)?;

		// Check dependencies
		self.CheckDependencies(metadata).await?;

		// Validate plugin capabilities and permissions
		self.ValidateCapabilitiesAndPermissions(plugin.as_ref().as_ref())?;

		// Setup sandbox configuration
		let sandbox = if self.EnableSandbox {
			plugin.SandboxConfig()
		} else {
			PluginSandboxConfig { enabled:false, ..Default::default() }
		};

		if sandbox.enabled {
			dev_log!(
				"extensions",
				"warn: [PluginManager] Plugin {} has an advisory sandbox \
				 config (enabled): Air applies no OS-level \
				 memory/CPU/network/filesystem/timeout isolation",
				metadata.id
			);
		}

		// Refuse malformed sandbox limits before running the plugin hook.
		sandbox.Validate().map_err(|e| {
			AirError::Plugin(format!(
				"Plugin {} has an invalid sandbox config: {}",
				metadata.id, e
			))
		})?;

		// Load plugin with timeout
		let LoadResult =
			tokio::time::timeout(self.StartupTimeout, plugin.OnLoad()).await;

		let _load_result = LoadResult
			.map_err(|_| {
				AirError::Plugin(format!(
					"Plugin {} load timeout after {:?}",
					metadata.name, self.StartupTimeout
				))
			})?
			.map_err(|e| {
				dev_log!(
					"extensions",
					"error: [PluginManager] Failed to load plugin {}: {}",
					metadata.name,
					e
				);

				e
			})?;

		// Register in map
		let _ = self.plugins.insert(
			metadata.id.clone(),
			PluginRegistry {
				LoadedAt:Some(Utc::now()),
				StartedAt:None,
				error:None,
				plugin:plugin.clone(),
				sandbox,
				state:PluginState::Loaded,
			},
		);

		dev_log!(
			"extensions",
			"[PluginManager] Plugin registered: {}",
			metadata.name
		);

		Ok(())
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
