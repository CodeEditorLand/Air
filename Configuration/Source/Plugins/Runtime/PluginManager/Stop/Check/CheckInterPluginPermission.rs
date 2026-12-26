impl Struct {
	/// Return whether `sender` may send `message` to `target`.
	///
	/// The sender's declared permissions are read from the plugin registry
	/// and an `InterPlugin { plugins, actions }` entry must list `target.id`
	/// (or `"*"`) in `plugins` and `message.action` (or `"*"`) in `actions`.
	/// A sender that declares no matching `InterPlugin` permission, or is not
	/// registered, is denied.
	pub fn CheckInterPluginPermission(
		&self,

		sender:&PluginMetadata,

		target:&PluginMetadata,

		message:&PluginMessage,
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
					let target_allowed = plugins
						.iter()
						.any(|each| each == "*" || each == &target.id);

					let action_allowed = actions
						.iter()
						.any(|each| each == "*" || each == &message.action);

					target_allowed && action_allowed
				},

				_ => false,
			}
		})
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
