//! # LibraryAir::Plugins::Runtime::PluginSandboxManager::Remove::IsSandboxed: return whether the stored config for `plugin_id` has `enabled` set; `false` when no config is stored

impl RuntimePluginSandboxManager {
	/// Return whether the stored config for `plugin_id` has `enabled` set;
	/// `false` when no config is stored.
	pub async fn IsSandboxed(&self, plugin_id: &str) -> bool {
		self.sandboxes.read(plugin_id, |_, s| s.enabled).unwrap_or(false)
	}
}

use std::sync::Arc;

use crate::{
	Plugins::Runtime::{
		PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		PluginSandboxManager::RuntimePluginSandboxManager,
	},
	Result,
};
