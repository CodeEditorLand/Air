//! # LibraryAir::Plugins::Runtime::PluginSandboxManager::Remove::RemoveSandbox: remove the config for `plugin_id`; absent ids are ignored

impl RuntimePluginSandboxManager {
	/// Remove the config for `plugin_id`; absent ids are ignored.
	pub async fn RemoveSandbox(&self, plugin_id: &str) {
		self.sandboxes.remove(plugin_id);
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
