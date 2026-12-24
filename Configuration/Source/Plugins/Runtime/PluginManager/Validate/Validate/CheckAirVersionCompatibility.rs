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
	/// Refuse when `VersionSatisfies(AirVersion, MinAirVersion)` is false, or
	/// when `MaxAirVersion` is set and does not satisfy `AirVersion`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` naming the required and current versions.
	pub fn CheckAirVersionCompatibility(
		&self,

		metadata:&PluginMetadata,
	) -> Result<()> {
		A!(Guard(
			self.VersionSatisfies(&self.AirVersion, &metadata.MinAirVersion),
			AirError::Plugin(format!(
				"Plugin requires Air version {} or higher, current: {}",
				metadata.MinAirVersion, self.AirVersion
			))
		));

		match &metadata.MaxAirVersion {
			Some(max_version) => {
				A!(Guard(
					self.VersionSatisfies(max_version, &self.AirVersion),
					AirError::Plugin(format!(
						"Plugin is incompatible with Air version {}, max \
						 supported: {}",
						self.AirVersion, max_version
					))
				));
			},

			None => {},
		}

		Ok(())
	}
}
