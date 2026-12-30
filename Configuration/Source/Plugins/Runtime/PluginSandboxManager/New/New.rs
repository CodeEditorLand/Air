impl Struct {

	/// Create an empty sandbox registry.
	pub fn new() -> Self { Self { sandboxes:Arc::new(BBTreeMap::new()) } }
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
