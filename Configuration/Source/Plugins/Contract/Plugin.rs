//! # LibraryAir::Plugins::Contract::Plugin: the plugin trait
//!
//! ## Contract
//!
//! - `Trait: PluginHooks + Send + Sync`: plugin trait extending `PluginHooks`
//!   with `metadata`, `SandboxConfig`, `permissions`, `Message`, `GetState`,
//!   `HasCapability` and `HasPermission`.
//! - Defaults: `SandboxConfig` returns `PluginSandboxConfig::default`,
//!   `permissions` returns an empty vector, `GetState` returns `Ok({})`,
//!   `HasCapability` and `HasPermission` return `false`.
//! - Refuses any `Message` the plugin does not override: the default returns
//!   `AirError::Plugin` naming the sender `from` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The default `Message` ignores the message payload and names `from` as the
//!   trait that cannot handle messages.
//! - `HasCapability` and `HasPermission` default to `false`; nothing in this
//!   trait enforces a permission.

use async_trait::async_trait;

use crate::AirError;
use crate::Plugins::Contract::PluginHooks::Trait as PluginHooks;
use crate::Plugins::Model::PluginMessage::Struct as PluginMessage;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Contract::PluginPermission::Enum as PluginPermission;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;

/// Plugin trait: metadata, sandbox configuration, permissions, message
/// handling, state and capability checks on top of `PluginHooks`.
#[async_trait]
pub trait Trait: PluginHooks + Send + Sync {
	/// Return the plugin's metadata.
	fn metadata(&self) -> &PluginMetadata;

	/// Return the plugin's sandbox configuration; defaults to
	/// `PluginSandboxConfig::default`.
	fn SandboxConfig(&self) -> PluginSandboxConfig {
		PluginSandboxConfig::default()
	}

	/// Return the plugin's requested permissions; defaults to an empty
	/// vector.
	fn permissions(&self) -> Vec<PluginPermission> { vec![] }

	/// Handle an inter-plugin message; the default refuses every message with
	/// `AirError::Plugin` naming `from`.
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

	/// Return plugin state for diagnostics; defaults to an empty JSON object.
	async fn GetState(&self) -> Result<serde_json::Value> {
		Ok(serde_json::json!({}))
	}

	/// Report whether the plugin has `_capability`; defaults to `false`.
	fn HasCapability(&self, _capability:&str) -> bool { false }

	/// Report whether the plugin has `_permission`; defaults to `false`.
	fn HasPermission(&self, _permission:&PluginPermission) -> bool { false }
}
