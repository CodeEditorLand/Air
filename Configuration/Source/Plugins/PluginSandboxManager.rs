//! # Air::Plugins::PluginSandboxManager: sandbox registry
//!
//! ## What this is
//!
//! Creates, retrieves and removes per-plugin sandboxes in a shared map, and
//! checks sandbox state.
//!
//! ## What it refuses
//!
//! - Nothing locally: operations return `Result`; an unknown plugin id yields
//!   `None` from `GetSandbox`.

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{Plugins::PluginSandboxConfig::PluginSandboxConfig, Result};

/// Plugin sandbox manager
pub struct PluginSandboxManager {
	sandboxes:Arc<BBTreeMap<String, PluginSandboxConfig>>,
}

impl PluginSandboxManager {
	/// Create a new sandbox manager
	pub fn new() -> Self { Self { sandboxes:Arc::new(BBTreeMap::new()) } }

	/// Create a sandbox for a plugin
	pub async fn CreateSandbox(
		&self,

		plugin_id:String,

		config:PluginSandboxConfig,
	) -> Result<()> {
		let _ = self.sandboxes.insert(plugin_id, config);

		Ok(())
	}

	/// Get sandbox configuration
	pub async fn GetSandbox(
		&self,

		plugin_id:&str,
	) -> Option<PluginSandboxConfig> {
		self.sandboxes.get_cloned(plugin_id)
	}

	/// Remove a sandbox
	pub async fn RemoveSandbox(&self, plugin_id:&str) {
		self.sandboxes.remove(plugin_id);
	}

	/// Check if a plugin is running in a sandbox
	pub async fn IsSandboxed(&self, plugin_id:&str) -> bool {
		self.sandboxes.read(plugin_id, |_, s| s.enabled).unwrap_or(false)
	}
}

impl Default for PluginSandboxManager {
	fn default() -> Self { Self::new() }
}
