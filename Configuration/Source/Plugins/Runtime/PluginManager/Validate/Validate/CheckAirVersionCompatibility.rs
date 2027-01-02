//! # LibraryAir::Plugins::Runtime::PluginManager::Validate::Validate::CheckAirVersionCompatibility: refuse when `VersionSatisfies(AirVersion, MinAirVersion)` is false, or when `MaxAirVersion` is set and does not satisfy `AirVersion`

impl RuntimePluginManager {
	/// Refuse when `VersionSatisfies(AirVersion, MinAirVersion)` is false, or
	/// when `MaxAirVersion` is set and does not satisfy `AirVersion`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` naming the required and current versions.
	pub fn CheckAirVersionCompatibility(
		&self,

		metadata: &PluginMetadata,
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
