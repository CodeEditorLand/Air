//! # LibraryAir::Plugins::Runtime::PluginSandboxConfig: sandbox limits and access
//!
//! ## Contract
//!
//! - `PluginSandboxConfig { enabled, MaxMemoryMb, MaxCPUPercent,
//!   NetworkAllowed, FilesystemAllowed, AllowedPaths, TimeoutSecs }`:
//!   serializable sandbox settings with field names as serde keys.
//! - `Default::default() -> Self`: enabled, 128 MB memory cap, 10% CPU cap, 30
//!   s timeout, network and filesystem denied, no allowed paths.
//! - `Validate(&self) -> Result<()>`: refuses a zero memory cap, a CPU cap that
//!   is not finite or outside `(0, 100]`, a zero timeout, an empty, NUL-bearing
//!   or `..`-bearing allowed path, and allowed paths without
//!   `FilesystemAllowed` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the plugin host owns enforcement,
//!   and Air currently implements none (see below).
//! - `Validate` checks the stored values only; the struct itself stores
//!   whatever it is given, and `PluginManager::register` and
//!   `PluginSandboxManager::CreateSandbox` are the callers that refuse an
//!   invalid config.
//! - `enabled` is the only lowercase serde key; the remaining fields keep their
//!   PascalCase names.
//! - Enforcement is not implemented in Air: the plugin host stores and logs
//!   this config, but a sandbox-enabled plugin still runs with the host user's
//!   rights and no OS-level memory, CPU, network, filesystem or timeout limit
//!   is applied. The fields are advisory until a platform sandbox (Job Objects,
//!   seccomp/cgroups, `sandbox-exec`) is wired into
//!   `PluginLoader::LoadedPlugin::Spawn`.

pub mod ImplDefault;

pub mod Validate;

/// Sandbox configuration for a plugin; the host, not this struct, enforces it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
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

use serde::{Deserialize, Serialize};
