//! # LibraryAir::Plugins::Runtime::PluginManager::Stop::Check::CheckInterPluginPermission: return whether `sender` may send `message` to `target`

impl RuntimePluginManager {
	/// Return whether `sender` may send `message` to `target`.
	///
	/// The sender's declared permissions are read from the plugin registry
	/// and an `InterPlugin { plugins, actions }` entry must list `target.id`
	/// (or `"*"`) in `plugins` and `message.action` (or `"*"`) in `actions`.
	/// A sender that declares no matching `InterPlugin` permission, or is not
	/// registered, is denied.
	pub fn CheckInterPluginPermission(
		&self,

		sender: &PluginMetadata,

		target: &PluginMetadata,

		message: &PluginMessage,
	) -> bool {
		let Some(plugin) = self
			.plugins
			.read(&sender.id, |_, registry| registry.plugin.clone())
		else {
			return false;
		};

		plugin.permissions().iter().any(|permission| {
			match permission {
				PluginPermission::InterPlugin { plugins, actions } => {
					plugins.iter().any(|each| each == "*" || each == &target.id)
						&& actions
							.iter()
							.any(|each| each == "*" || each == &message.action)
				},

				_ => false,
			}
		})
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
