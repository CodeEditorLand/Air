use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::Plugins::Runtime::PluginSandboxManager::Struct;

impl Struct {
	/// Create an empty sandbox registry.
	pub fn new() -> Self { Self { sandboxes:Arc::new(BBTreeMap::new()) } }
}
