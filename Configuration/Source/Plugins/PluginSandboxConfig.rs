//! # LibraryAir::Plugins::PluginSandboxConfig: sandbox limits and access
//!
//! ## Contract
//!
//! - `PluginSandboxConfig { enabled, MaxMemoryMb, MaxCPUPercent,
//!   NetworkAllowed, FilesystemAllowed, AllowedPaths, TimeoutSecs }`:
//!   serializable sandbox settings with field names as serde keys.
//! - `Default::default() -> Self`: enabled, 128 MB memory cap, 10% CPU cap, 30
//!   s timeout, network and filesystem denied, no allowed paths.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the plugin host owns enforcement,
//!   and Air currently implements none (see below).
//! - No field is validated: zero caps, percentages above 100 and empty allowed
//!   paths are accepted as written.
//! - `enabled` is the only lowercase serde key; the remaining fields keep their
//!   PascalCase names.
//! - Enforcement is not implemented in Air: the plugin host stores and logs
//!   this config, but a sandbox-enabled plugin still runs with the host user's
//!   rights and no OS-level memory, CPU, network, filesystem or timeout limit
//!   is applied. The fields are advisory until a platform sandbox (Job
//!   Objects, seccomp/cgroups, `sandbox-exec`) is wired into
//!   `PluginLoader::LoadedPlugin::Spawn`.

use serde::{Deserialize, Serialize};

/// Sandbox configuration for a plugin; the host, not this struct, enforces it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSandboxConfig {
	/// Whether the sandbox is enabled for the plugin; default `true`.
	pub enabled:bool,

	/// Memory cap in megabytes; default `Some(128)`.
	pub MaxMemoryMb:Option<u64>,

	/// CPU cap as a percentage; default `Some(10.0)`.
	pub MaxCPUPercent:Option<f64>,

	/// Whether network access is allowed; default `false`.
	pub NetworkAllowed:bool,

	/// Whether filesystem access is allowed; default `false`.
	pub FilesystemAllowed:bool,

	/// Paths the sandbox may access; default empty.
	pub AllowedPaths:Vec<String>,

	/// Timeout in seconds; default `Some(30)`.
	pub TimeoutSecs:Option<u64>,
}

impl Default for PluginSandboxConfig {
	/// Return the default sandbox: enabled, 128 MB, 10% CPU, 30 s, no network
	/// or filesystem, no allowed paths.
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
