impl Struct {
	/// Remove the config for `plugin_id`; absent ids are ignored.
	pub async fn RemoveSandbox(&self, plugin_id:&str) {
		self.sandboxes.remove(plugin_id);
	}
}

use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::Plugins::Runtime::PluginSandboxManager::Struct;
