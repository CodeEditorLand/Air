use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::Plugins::Runtime::PluginSandboxManager::Struct;

impl Default for Struct {
	/// Return an empty registry, equivalent to `new()`.
	fn default() -> Self { Self::new() }
}
