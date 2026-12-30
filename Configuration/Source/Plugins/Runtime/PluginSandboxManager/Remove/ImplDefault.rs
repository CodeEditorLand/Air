impl Default for Struct {
	/// Return an empty registry, equivalent to `new()`.
	fn default() -> Self { Self::new() }
}

use std::sync::Arc;


use crate::{
	Plugins::Runtime::{
		PluginSandboxConfig::Struct as PluginSandboxConfig,
		PluginSandboxManager::Struct,
	},
	Result,
};
