//! # LibraryAir::Plugins::Runtime::PluginSandboxManager::Remove::ImplDefault: return an empty registry, equivalent to `new()`

impl Default for RuntimePluginSandboxManager {
	/// Return an empty registry, equivalent to `new()`.
	fn default() -> Self { Self::new() }
}

use std::sync::Arc;

use crate::{
	Plugins::Runtime::{
		PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		PluginSandboxManager::RuntimePluginSandboxManager,
	},
	Result,
};
