use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::Plugins::Runtime::PluginSandboxManager::Struct;

impl Struct {
	/// Return whether the stored config for `plugin_id` has `enabled` set;
	/// `false` when no config is stored.
	pub async fn IsSandboxed(&self, plugin_id:&str) -> bool {
		self.sandboxes.read(plugin_id, |_, s| s.enabled).unwrap_or(false)
	}
}
