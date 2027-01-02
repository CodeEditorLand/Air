//! # LibraryAir::Plugins::Runtime::PluginManager::Validate::Validate::CheckDependencies: refuse a missing non-optional dependency, a dependency below `MinVersion` or above `MaxVersion`, or a non-optional dependency whose state is neither `Running` nor `Loaded`

impl RuntimePluginManager {
	/// Refuse a missing non-optional dependency, a dependency below
	/// `MinVersion` or above `MaxVersion`, or a non-optional dependency whose
	/// state is neither `Running` nor `Loaded`.
	///
	/// An absent optional dependency is allowed; an optional dependency that
	/// is registered must still satisfy `MinVersion` and `MaxVersion`, but
	/// its state is not checked.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for the first failing dependency.
	pub async fn CheckDependencies(
		&self,

		metadata: &PluginMetadata,
	) -> Result<()> {
		for dep in &metadata.dependencies {
			let DepPlugin = self.plugins.read(&dep.PluginID, |_, registry| {
				(registry.plugin.metadata().version.clone(), registry.state)
			});

			let Some((DepVersion, DepState)) = DepPlugin else {
				if dep.optional {
					continue;
				}

				return Err(AirError::Plugin(format!(
					"Required dependency not found: {}",
					dep.PluginID
				)));
			};

			A!(Guard(
				self.VersionSatisfies(&DepVersion, &dep.MinVersion),
				AirError::Plugin(format!(
					"Dependency {} version {} does not satisfy requirement {}",
					dep.PluginID, DepVersion, dep.MinVersion
				))
			));

			match &dep.MaxVersion {
				Some(MaxVersion) => {
					A!(Guard(
						self.VersionSatisfies(MaxVersion, &DepVersion),
						AirError::Plugin(format!(
							"Dependency {} version {} exceeds maximum \
							 requirement {}",
							dep.PluginID, DepVersion, MaxVersion
						))
					));
				},

				None => {},
			}

			if !dep.optional
				&& DepState != PluginState::Running
				&& DepState != PluginState::Loaded
			{
				return Err(AirError::Plugin(format!(
					"Dependency {} is not ready (state: {:?})",
					dep.PluginID, DepState
				)));
			}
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
