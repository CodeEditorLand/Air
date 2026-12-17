//! # Air::Plugins::Plugin: the plugin trait
//!
//! ## What this is
//!
//! The plugin trait extending `PluginHooks` with metadata, sandbox
//! configuration, permissions, inter-plugin message handling, state and
//! capability checks.
//!
//! ## What it refuses
//!
//! - An unimplemented message handler: the default returns
//!   `AirError::Plugin`; hooks propagate their own `Result` errors.

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		PluginHooks::Trait as PluginHooks,
		PluginMessage::PluginMessage,
		PluginMetadata::Struct as PluginMetadata,
		PluginPermission::Enum as PluginPermission,
		PluginSandboxConfig::PluginSandboxConfig,
	},
	Result,
};

/// Trait interface trait
#[async_trait]
pub trait Trait: PluginHooks + Send + Sync {
	/// Get plugin metadata
	fn metadata(&self) -> &PluginMetadata;

	/// Get plugin sandbox configuration
	fn sandbox_config(&self) -> PluginSandboxConfig {
		PluginSandboxConfig::default()
	}

	/// Get plugin permissions
	fn permissions(&self) -> Vec<PluginPermission> { vec![] }

	/// Handle inter-plugin message
	async fn Message(
		&self,

		from:&str,

		_message:&PluginMessage,
	) -> Result<PluginMessage> {
		Err(AirError::Plugin(format!(
			"Trait {} does not handle messages",
			from
		)))
	}

	/// Get plugin state for diagnostics
	async fn get_state(&self) -> Result<serde_json::Value> {
		Ok(serde_json::json!({}))
	}

	/// Check if plugin has specific capability
	fn has_capability(&self, _capability:&str) -> bool { false }

	/// Check if plugin has specific permission
	fn has_permission(&self, _permission:&PluginPermission) -> bool { false }
}
