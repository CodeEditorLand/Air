//! # LibraryAir::Plugins::Runtime::PluginSandboxManager::New::New: create an empty sandbox registry

impl RuntimePluginSandboxManager {
	/// Create an empty sandbox registry.
	pub fn new() -> Self { Self { sandboxes: Arc::new(BBTreeMap::new()) } }
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	Plugins::Runtime::{
		PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		PluginSandboxManager::RuntimePluginSandboxManager,
	},
	Result,
};
