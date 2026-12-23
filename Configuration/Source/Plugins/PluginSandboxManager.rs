//! # LibraryAir::Plugins::PluginSandboxManager: sandbox registry
//!
//! ## Contract
//!
//! - `new() -> Self`: creates an empty sandbox map.
//! - `CreateSandbox(<PluginID>, <Config>) -> Result<()>`: stores the config
//!   under the plugin id, replacing any existing entry; always returns `Ok`.
//! - `GetSandbox(<PluginID>) -> Option<PluginSandboxConfig>`: returns a clone
//!   of the stored config, or `None` when absent.
//! - `RemoveSandbox(<PluginID>)`: removes the entry; absent ids are ignored.
//! - `IsSandboxed(<PluginID>) -> bool`: the stored config's `enabled` flag, or
//!   `false` when absent.
//! - `MUST NOT` enforce any sandbox limit; the manager only stores configs.
//!
//! ## Limits
//!
//! - No method validates `PluginSandboxConfig` or reports an error; the
//!   `Result` return of `CreateSandbox` is always `Ok(())`.
//! - `IsSandboxed` tests the `enabled` flag, not whether a process is running.
//! - The async methods perform no `.await`.
//! - The registry is advisory: a stored config is reported by
//!   `Plugin::SandboxConfig` and `PluginManager`, but nothing in Air enforces
//!   its memory, CPU, network, filesystem, allowed-path or timeout limits.

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{Plugins::PluginSandboxConfig::PluginSandboxConfig, Result};

/// Registry of per-plugin sandbox configurations.
pub struct PluginSandboxManager {
	/// Configurations keyed by plugin id.
	sandboxes:Arc<BBTreeMap<String, PluginSandboxConfig>>,
}

impl PluginSandboxManager {
	/// Create an empty sandbox registry.
	pub fn new() -> Self { Self { sandboxes:Arc::new(BBTreeMap::new()) } }

	/// Store `config` under `plugin_id`, replacing any existing config.
	///
	/// # Errors
	///
	/// Currently infallible; returns `Ok(())` unconditionally.
	pub async fn CreateSandbox(
		&self,

		plugin_id:String,

		config:PluginSandboxConfig,
	) -> Result<()> {
		let _ = self.sandboxes.insert(plugin_id, config);

		Ok(())
	}

	/// Return a clone of the stored config for `plugin_id`, or `None`.
	pub async fn GetSandbox(
		&self,

		plugin_id:&str,
	) -> Option<PluginSandboxConfig> {
		self.sandboxes.get_cloned(plugin_id)
	}

	/// Remove the config for `plugin_id`; absent ids are ignored.
	pub async fn RemoveSandbox(&self, plugin_id:&str) {
		self.sandboxes.remove(plugin_id);
	}

	/// Return whether the stored config for `plugin_id` has `enabled` set;
	/// `false` when no config is stored.
	pub async fn IsSandboxed(&self, plugin_id:&str) -> bool {
		self.sandboxes.read(plugin_id, |_, s| s.enabled).unwrap_or(false)
	}
}

impl Default for PluginSandboxManager {
	/// Return an empty registry, equivalent to `new()`.
	fn default() -> Self { Self::new() }
}
