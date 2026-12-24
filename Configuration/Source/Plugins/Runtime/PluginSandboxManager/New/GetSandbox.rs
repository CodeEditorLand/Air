use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::Plugins::Runtime::PluginSandboxManager::Struct;

impl Struct {
	/// Return a clone of the stored config for `plugin_id`, or `None`.
	pub async fn GetSandbox(
		&self,

		plugin_id:&str,
	) -> Option<PluginSandboxConfig> {
		self.sandboxes.get_cloned(plugin_id)
	}
}
