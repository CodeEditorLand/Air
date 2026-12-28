impl Struct {

	/// Validate `plugin_id` and `config`, then store `config` under
	/// `plugin_id`, replacing any existing config.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when `plugin_id` is empty or `config`
	/// fails `PluginSandboxConfig::Validate`; the registry is left
	/// unchanged on error.
	pub async fn CreateSandbox(
		&self,

		plugin_id:String,

		config:PluginSandboxConfig,
	) -> Result<()> {
		if plugin_id.trim().is_empty() {
			return Err(crate::AirError::Plugin(
				"Sandbox plugin id cannot be empty".to_string(),
			));
		}

		config.Validate()?;

		let _ = self.sandboxes.insert(plugin_id, config);

		Ok(())
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	Plugins::Runtime::{
		PluginSandboxConfig::Struct as PluginSandboxConfig,
		PluginSandboxManager::Struct,
	},
	Result,
};
