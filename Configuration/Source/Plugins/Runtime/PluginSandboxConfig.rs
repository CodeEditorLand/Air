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
//! ## Enforcement
//!
//! `PluginLoader::LoadedPlugin::Spawn` enforces the effective config (this
//! struct from the manifest, or the host's config installed through
//! `Plugin::SetSandboxConfig`) through `PluginSandbox`:
//!
//! - Windows: `MaxMemoryMb` caps committed memory per process and per job,
//!   `MaxCPUPercent` is a hard Job Object CPU rate cap, `TimeoutSecs`
//!   terminates the job, and the job is killed when its handle closes or the
//!   host exits; breakaway is disallowed. `NetworkAllowed`, `FilesystemAllowed`
//!   and `AllowedPaths` are advisory on Windows.
//! - Linux/other Unix: `MaxMemoryMb` is `RLIMIT_AS` (address space),
//!   `TimeoutSecs` and `Stop` kill the child's process group, and the child
//!   dies with Air on Linux/Android (`PR_SET_PDEATHSIG`). `MaxCPUPercent`,
//!   `NetworkAllowed`, `FilesystemAllowed` and `AllowedPaths` are advisory on
//!   Linux.
//! - macOS: a `sandbox-exec` profile enforces `NetworkAllowed`,
//!   `FilesystemAllowed` and `AllowedPaths`; `MaxMemoryMb` is `RLIMIT_AS` and
//!   `TimeoutSecs` kills the process group. `MaxCPUPercent` is advisory on
//!   macOS.
//!
//! ## Limits
//!
//! - `Validate` checks the stored values only; the struct itself stores
//!   whatever it is given, and `PluginManager::register` and
//!   `PluginSandboxManager::CreateSandbox` are the callers that refuse an
//!   invalid config.
//! - `enabled` is the only lowercase serde key; the remaining fields keep their
//!   PascalCase names.
//! - A disabled config (`enabled: false`) runs the plugin with the host user's
//!   rights and no OS limits; `PluginManager::WithConfig(false)` disables the
//!   sandbox for every plugin it registers.
//! - With the default config a sandboxed plugin process is terminated after
//!   `TimeoutSecs` (30 s) unless the manifest or host sets a longer timeout or
//!   `TimeoutSecs: null` for an unbounded lifetime.
//! - Enforcement is process-level only: the plugin runs as the host user,
//!   `PluginPermission` host lists are not consulted, and `System`/`Custom`
//!   permissions stay structural.

pub mod ImplDefault;

pub mod Validate;

/// Sandbox configuration for a plugin; the host, not this struct, enforces it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSandboxConfiguration {
	/// Whether the sandbox is enabled for the plugin; default `true`.
	pub enabled: bool,

	/// Memory cap in megabytes; default `Some(128)`.
	pub MaxMemoryMb: Option<u64>,

	/// CPU cap as a percentage; default `Some(10.0)`.
	pub MaxCPUPercent: Option<f64>,

	/// Whether network access is allowed; default `false`.
	pub NetworkAllowed: bool,

	/// Whether filesystem access is allowed; default `false`.
	pub FilesystemAllowed: bool,

	/// Paths the sandbox may access; default empty.
	pub AllowedPaths: Vec<String>,

	/// Timeout in seconds; default `Some(30)`.
	pub TimeoutSecs: Option<u64>,
}

use serde::{Deserialize, Serialize};
