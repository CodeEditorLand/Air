impl Struct {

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

		metadata:&PluginMetadata,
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
