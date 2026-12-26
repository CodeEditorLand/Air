impl Struct {

	/// Validate `message`, require the sender and a `Running` target to be
	/// registered, consult `CheckInterPluginPermission`, and await the
	/// target's `Message` under `OperationTimeout`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when validation fails, an endpoint is
	/// missing, the target is not `Running`, permission is denied, or the
	/// send times out; returns the target's own error otherwise.
	pub async fn SendMessage(
		&self,

		message:PluginMessage,
	) -> Result<PluginMessage> {
		// Validate message
		message.validate()?;

		let (TargetState, plugin, TargetMetadata) = self
			.plugins
			.read(&message.to, |_, registry| {
				(
					registry.state,

					registry.plugin.clone(),

					registry.plugin.metadata().clone(),
				)
			})
			.ok_or_else(|| {
				AirError::Plugin(format!(
					"Target plugin not found: {}",

					message.to
				))
			})?;

		if TargetState != PluginState::Running {
			return Err(AirError::Plugin(format!(
				"Target plugin not running: {} (state: {:?})",

				message.to, TargetState
			)));
		}

		// Permission hook; currently always allows.
		let SenderMetadata = self
			.plugins
			.read(&message.from, |_, registry| {
				registry.plugin.metadata().clone()
			})
			.ok_or_else(|| {
				AirError::Plugin(format!(
					"Sender plugin not found: {}",

					message.from
				))
			})?;

		if !self.CheckInterPluginPermission(
			&SenderMetadata,

			&TargetMetadata,

			&message,
		) {
			return Err(AirError::Plugin(format!(
				"Permission denied: {} cannot send to {}",

				message.from, message.to
			)));
		}

		// Send message with timeout
		let SendResult = tokio::time::timeout(
			self.OperationTimeout,

			plugin.Message(&message.from, &message),
		)
		.await;

		SendResult.map_err(|_| {
			AirError::Plugin(format!(
				"Message send timeout: {} -> {}",

				message.from, message.to
			))
		})?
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
