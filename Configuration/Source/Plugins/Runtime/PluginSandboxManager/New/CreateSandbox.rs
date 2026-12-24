impl Struct {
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
}

use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::Plugins::Runtime::PluginSandboxManager::Struct;
