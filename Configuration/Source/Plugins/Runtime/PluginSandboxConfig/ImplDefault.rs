//! # LibraryAir::Plugins::Runtime::PluginSandboxConfig::ImplDefault: return the default sandbox: enabled, 128 MB, 10% CPU, 30 s, no network or filesystem, no allowed paths

impl Default for PluginSandboxConfiguration {
	/// Return the default sandbox: enabled, 128 MB, 10% CPU, 30 s, no network
	/// or filesystem, no allowed paths.
	fn default() -> Self {
		Self {
			AllowedPaths: vec![],

			FilesystemAllowed: false,

			MaxCPUPercent: Some(10.0),

			MaxMemoryMb: Some(128),

			NetworkAllowed: false,

			TimeoutSecs: Some(30),

			enabled: true,
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::Plugins::Runtime::PluginSandboxConfig::PluginSandboxConfiguration;
