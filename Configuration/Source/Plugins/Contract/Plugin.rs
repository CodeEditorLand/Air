//! # LibraryAir::Plugins::Contract::Plugin: the plugin trait
//!
//! ## Contract
//!
//! - `Trait: PluginHooks + Send + Sync`: plugin trait extending `PluginHooks`
//!   with `metadata`, `SandboxConfig`, `SetSandboxConfig`, `permissions`,
//!   `Message`, `GetState`, `HasCapability` and `HasPermission`.
//! - Defaults: `SandboxConfig` returns `PluginSandboxConfig::default`,
//!   `SetSandboxConfig` is a no-op, `permissions` returns an empty vector,
//!   `GetState` returns `Ok({})`, `HasCapability` and `HasPermission` return
//!   `false`.
//! - `SetSandboxConfig(&self, <Config>)`: replaces the plugin's effective
//!   sandbox configuration before loading; `PluginManager::register` calls it
//!   with the configuration it records, so `EnableSandbox` and the plugin's own
//!   `SandboxConfig` decide what `LoadedPlugin::Spawn` enforces.
//! - Refuses any `Message` the plugin does not override: the default returns
//!   `AirError::Plugin` naming the sender `from` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The default `Message` ignores the message payload and names `from` as the
//!   trait that cannot handle messages.
//! - `HasCapability` and `HasPermission` default to `false`; nothing in this
//!   trait enforces a permission.
//! - The default `SetSandboxConfig` is a no-op, so only plugins that store the
//!   configuration (such as `LoadedPlugin`) honor the host's effective config;
//!   others keep returning their own `SandboxConfig`.

/// Plugin trait: metadata, sandbox configuration, permissions, message
/// handling, state and capability checks on top of `PluginHooks`.
#[async_trait]
pub trait ContractPlugin: PluginHooks + Send + Sync {
	/// Return the plugin's metadata.
	fn metadata(&self) -> &PluginMetadata;

	/// Return the plugin's sandbox configuration; defaults to
	/// `PluginSandboxConfig::default`.
	fn SandboxConfig(&self) -> PluginSandboxConfig {
		PluginSandboxConfig::default()
	}

	/// Replace the plugin's effective sandbox configuration with `_config`
	/// before it is loaded; defaults to a no-op.
	fn SetSandboxConfig(&self, _config: PluginSandboxConfig) {}

	/// Return the plugin's requested permissions; defaults to an empty
	/// vector.
	fn permissions(&self) -> Vec<PluginPermission> { vec![] }

	/// Handle an inter-plugin message; the default refuses every message with
	/// `AirError::Plugin` naming `from`.
	async fn Message(
		&self,

		from: &str,

		_message: &PluginMessage,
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
	fn HasCapability(&self, _capability: &str) -> bool { false }

	/// Report whether the plugin has `_permission`; defaults to `false`.
	fn HasPermission(&self, _permission: &PluginPermission) -> bool { false }
}

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
			PluginPermission::ContractPluginPermission as PluginPermission,
		},
		Model::PluginMessage::ModelPluginMessage as PluginMessage,
		Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	},
	Result,
};
