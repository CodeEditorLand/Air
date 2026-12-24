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
