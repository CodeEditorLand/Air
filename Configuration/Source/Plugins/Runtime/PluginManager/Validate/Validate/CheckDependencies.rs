impl Struct {
	/// Refuse a missing non-optional dependency, a version below
	/// `MinVersion` or above `MaxVersion`, or a dependency whose state is
	/// neither `Running` nor `Loaded`; `optional` dependencies are skipped.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for the first failing dependency.
	pub async fn CheckDependencies(
		&self,

		metadata:&PluginMetadata,
	) -> Result<()> {
		for dep in &metadata.dependencies {
			if !dep.optional {
				let DepPlugin = self
					.plugins
					.read(&dep.PluginID, |_, registry| {
						(
							registry.plugin.metadata().version.clone(),
							registry.state,
						)
					})
					.ok_or_else(|| {
						AirError::Plugin(format!(
							"Required dependency not found: {}",
							dep.PluginID
						))
					})?;

				let DepVersion = &DepPlugin.0;

				A!(Guard(
					self.VersionSatisfies(DepVersion, &dep.MinVersion),
					AirError::Plugin(format!(
						"Dependency {} version {} does not satisfy \
						 requirement {}",
						dep.PluginID, DepVersion, dep.MinVersion
					))
				));

				match &dep.MaxVersion {
					Some(MaxVersion) => {
						A!(Guard(
							self.VersionSatisfies(MaxVersion, DepVersion),
							AirError::Plugin(format!(
								"Dependency {} version {} exceeds maximum \
								 requirement {}",
								dep.PluginID, DepVersion, MaxVersion
							))
						));
					},

					None => {},
				}

				if DepPlugin.1 != PluginState::Running
					&& DepPlugin.1 != PluginState::Loaded
				{
					return Err(AirError::Plugin(format!(
						"Dependency {} is not ready (state: {:?})",
						dep.PluginID, DepPlugin.1
					)));
				}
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
