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
