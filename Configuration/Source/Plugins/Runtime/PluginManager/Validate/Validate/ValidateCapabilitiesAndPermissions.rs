//! # LibraryAir::Plugins::Runtime::PluginManager::Validate::Validate::ValidateCapabilitiesAndPermissions: validate every permission the plugin declares and log a warning for each filesystem-write or network request

impl RuntimePluginManager {
	/// Validate every permission the plugin declares and log a warning for
	/// each filesystem-write or network request.
	///
	/// A permission is refused when it grants nothing or is malformed:
	/// `Filesystem` needs at least one of `read`/`write` and at least one
	/// allowed path without a NUL byte or a `..` component; `Network` needs
	/// at least one of `outbound`/`inbound` and at least one non-empty host
	/// without whitespace or NUL bytes; `System` needs `cpu` or `memory`;
	/// `InterPlugin` needs at least one non-empty plugin and action entry;
	/// `Custom` needs a non-empty name.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` naming the plugin and the first invalid
	/// permission.
	pub fn ValidateCapabilitiesAndPermissions(
		&self,

		plugin: &dyn Plugin,
	) -> Result<()> {
		let plugin_id = &plugin.metadata().id;

		let permissions = plugin.permissions();

		for permission in &permissions {
			match permission {
				PluginPermission::Filesystem { read, write, paths } => {
					if !read && !write {
						return Err(invalid_permission(
							plugin_id,
							"Filesystem permission grants neither read nor \
							 write",
						));
					}

					if paths.is_empty() {
						return Err(invalid_permission(
							plugin_id,
							"Filesystem permission has no allowed paths",
						));
					}

					for path in paths {
						if path.trim().is_empty() {
							return Err(invalid_permission(
								plugin_id,
								"Filesystem permission contains an empty path",
							));
						}

						if path.contains('\0') {
							return Err(invalid_permission(
								plugin_id,
								"Filesystem permission path contains a NUL \
								 byte",
							));
						}

						if std::path::Path::new(path).components().any(|part| {
							matches!(part, std::path::Component::ParentDir)
						}) {
							return Err(invalid_permission(
								plugin_id,
								"Filesystem permission path contains '..'",
							));
						}
					}

					if *write {
						dev_log!(
							"extensions",
							"warn: [PluginManager] Plugin {} requests \
							 filesystem write access",
							plugin_id
						);
					}
				},

				PluginPermission::Network { outbound, inbound, hosts } => {
					if !outbound && !inbound {
						return Err(invalid_permission(
							plugin_id,
							"Network permission grants neither outbound nor \
							 inbound",
						));
					}

					if hosts.is_empty() {
						return Err(invalid_permission(
							plugin_id,
							"Network permission has no allowed hosts",
						));
					}

					for host in hosts {
						if host.trim().is_empty() {
							return Err(invalid_permission(
								plugin_id,
								"Network permission contains an empty host",
							));
						}

						if host.contains('\0')
							|| host.chars().any(char::is_whitespace)
						{
							return Err(invalid_permission(
								plugin_id,
								"Network permission host contains whitespace \
								 or a NUL byte",
							));
						}
					}

					dev_log!(
						"extensions",
						"warn: [PluginManager] Plugin {} requests network access",
						plugin_id
					);
				},

				PluginPermission::System { cpu, memory } => {
					if !cpu && !memory {
						return Err(invalid_permission(
							plugin_id,
							"System permission grants neither cpu nor memory",
						));
					}
				},

				PluginPermission::InterPlugin { plugins, actions } => {
					if plugins.is_empty() || actions.is_empty() {
						return Err(invalid_permission(
							plugin_id,
							"InterPlugin permission needs at least one plugin \
							 and one action",
						));
					}

					for entry in plugins.iter().chain(actions.iter()) {
						if entry.trim().is_empty() || entry.contains('\0') {
							return Err(invalid_permission(
								plugin_id,
								"InterPlugin permission contains an empty or \
								 NUL-bearing entry",
							));
						}
					}
				},

				PluginPermission::Custom(name) => {
					if name.trim().is_empty() || name.contains('\0') {
						return Err(invalid_permission(
							plugin_id,
							"Custom permission name cannot be empty or \
							 contain a NUL byte",
						));
					}
				},
			}
		}

		Ok(())
	}
}

/// Build the refusal for one malformed permission declaration.
fn invalid_permission(plugin_id: &str, reason: &str) -> AirError {
	AirError::Plugin(format!(
		"Plugin {} declares an invalid permission: {}",
		plugin_id, reason
	))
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
