//! # LibraryAir::Plugins::Runtime::PluginSandboxManager::New::GetSandbox: return a clone of the stored config for `plugin_id`, or `None`

impl RuntimePluginSandboxManager {
	/// Return a clone of the stored config for `plugin_id`, or `None`.
	pub async fn GetSandbox(
		&self,

		plugin_id: &str,
	) -> Option<PluginSandboxConfig> {
		self.sandboxes.get_cloned(plugin_id)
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
