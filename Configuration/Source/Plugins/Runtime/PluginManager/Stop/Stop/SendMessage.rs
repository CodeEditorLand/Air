//! # LibraryAir::Plugins::Runtime::PluginManager::Stop::Stop::SendMessage: validate `message`, require the sender and a `Running` target to be registered, consult `CheckInterPluginPermission`, and await the target's `Message` under `OperationTimeout`

impl RuntimePluginManager {
	/// Validate `message`, require the sender and a `Running` target to be
	/// registered, consult `CheckInterPluginPermission`, and await the
	/// target's `Message` under `OperationTimeout`. A delivered message is
	/// appended to the bounded `MessageQueue` history.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when validation fails, an endpoint is
	/// missing, the target is not `Running`, permission is denied, or the
	/// send times out; returns the target's own error otherwise.
	pub async fn SendMessage(
		&self,

		message: PluginMessage,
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

		// Enforce the sender's declared InterPlugin permissions.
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

		let Reply = SendResult.map_err(|_| {
			AirError::Plugin(format!(
				"Message send timeout: {} -> {}",
				message.from, message.to
			))
		})??;

		// Record the delivered message in the bounded history.
		{
			let mut Queue = self.MessageQueue.write().await;

			if Queue.len() >= 1000 {
				let _ = Queue.remove(0);
			}

			Queue.push(message);
		}

		Ok(Reply)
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
