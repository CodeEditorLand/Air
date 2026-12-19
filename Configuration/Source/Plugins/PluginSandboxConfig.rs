//! # Air::Plugins::PluginSandboxConfig: sandbox limits and access
//!
//! ## What this is
//!
//! The serializable sandbox configuration of a plugin: enabled flag, memory
//! and CPU caps, network/filesystem flags, allowed paths and timeout
//! (defaults enabled, 128 MB, 10% CPU, no network/filesystem, 30 s).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a config struct; the plugin host owns
//!   enforcement.

use serde::{Deserialize, Serialize};

/// Plugin sandbox configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSandboxConfig {
	pub enabled:bool,

	pub MaxMemoryMb:Option<u64>,

	pub MaxCPUPercent:Option<f64>,

	pub NetworkAllowed:bool,

	pub FilesystemAllowed:bool,

	pub AllowedPaths:Vec<String>,

	pub TimeoutSecs:Option<u64>,
}

impl Default for PluginSandboxConfig {
	fn default() -> Self {
		Self {
			AllowedPaths:vec![],

			FilesystemAllowed:false,

			MaxCPUPercent:Some(10.0),

			MaxMemoryMb:Some(128),

			NetworkAllowed:false,

			TimeoutSecs:Some(30),

			enabled:true,
		}
	}
}
