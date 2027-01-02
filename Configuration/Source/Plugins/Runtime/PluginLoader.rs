//! # LibraryAir::Plugins::Runtime::PluginLoader: plugin discovery and loading
//!
//! ## Contract
//!
//! - `PluginLoader { PluginPaths }`: discovery paths, defaulting to
//!   `/usr/local/lib/Air/plugins` and `~/.local/share/Air/plugins`;
//!   `AddPath(<Path>)` appends one.
//! - `DiscoverAll(&self) -> Result<Vec<PluginDiscoveryResult>>`: calls
//!   `DiscoverInPath` for each path, logs a warning on tag `extensions` when
//!   one fails, and returns the collected results.
//! - `DiscoverInPath(&self, <Path>) -> Result<Vec<PluginDiscoveryResult>>`:
//!   expands a leading `~` through `ConfigurationManager::ExpandPath` (the
//!   platform home directory, accepting both `/` and `\` after `~`), scans each
//!   subdirectory for a `plugin.json` manifest, parses it as `PluginManifest`
//!   and returns one result per manifest with `plugin_id` = `metadata.id`,
//!   `enabled: true`, in manifest-path order; a missing directory yields an
//!   empty list, an unreadable or invalid manifest is skipped, and an
//!   unreadable directory is an `AirError::FileSystem` error.
//! - `LoadFromDiscovery(&self, <Discovery>) -> Result<Arc<Box<dyn Plugin>>>`:
//!   reads `<Discovery>.ManifestPath`, parses the manifest, refuses a manifest
//!   whose `plugin.id` differs from `<Discovery>.plugin_id`, refuses an empty
//!   `main` or a `main` that does not exist beside the manifest, and returns a
//!   `LoadedPlugin` carrying the manifest metadata, sandbox configuration and
//!   resolved entry point (mechanism: `Result`).
//! - `LoadedPlugin` runs its `main` entry when it is a native executable: a
//!   Windows `.exe` or a Unix file with an execute bit. `OnLoad` and `OnStart`
//!   spawn the process with `AIR_PLUGIN_ID` and `AIR_PLUGIN_MANIFEST` in its
//!   environment and its working directory beside the manifest, under the OS
//!   sandbox described below, capturing stdout/stderr lines into a bounded
//!   200-line / 4096-character-per-line ring and the `extensions` dev log;
//!   `OnStop` and `OnUnload` terminate the sandbox, then kill and reap the
//!   child. A JavaScript/TypeScript entry
//!   (`.js`/`.mjs`/`.cjs`/`.ts`/`.mts`/`.cts`), a `.wasm` module, a batch file
//!   or any other non-executable entry is refused by `OnLoad`/`OnStart` with
//!   `AirError::Plugin` naming the entry, because Air has no script or WASM
//!   plugin runtime.
//! - Sandbox enforcement: the effective `PluginSandboxConfig` is the manifest's
//!   `sandbox` section, replaced by `Plugin::SetSandboxConfig` when
//!   `PluginManager::register` installs the host config; `None` means the
//!   default (enabled, 128 MB, 10 % CPU, 30 s, no network or filesystem). When
//!   enabled, `PluginSandbox::Prepare` builds the `Hosted::Process::Specification`
//!   policy fields and `PluginSandbox::Attach` maps the Windows policy onto the
//!   owned-lease limits; the one Hosted owned lease carries them at spawn: on
//!   Windows its Job Object gets per-process and job-wide committed-memory caps
//!   (`MaxMemoryMb`), a hard CPU rate cap (`MaxCPUPercent`), kill-on-job-close,
//!   die-on-unhandled-exception and no breakaway, and the Hosted lease watcher
//!   terminates the job after `TimeoutSecs`; on Linux/other Unix `RLIMIT_AS`
//!   from `MaxMemoryMb`, a new process group killed by `Stop` and the timeout,
//!   and `PR_SET_PDEATHSIG(SIGKILL)` on Linux/Android; on macOS a
//!   `sandbox-exec` profile enforcing `NetworkAllowed`, `FilesystemAllowed` and
//!   `AllowedPaths` plus the Unix limits. If the required job limits cannot be
//!   attached the Hosted owner kills and reaps the child and `Spawn` returns
//!   `AirError::Plugin`.
//! - A child that exited on its own is detected on the next `OnLoad`/`OnStart`
//!   or `GetState` call: its exit status is recorded in `lastExit`, logged as
//!   an error, and the next spawn starts a fresh child. `GetState` answers `{
//!   kind, lastExit, output, running }` so the manager and diagnostics can see
//!   the captured tail and whether the child is still alive.
//!
//! ## Limits
//!
//! - A plugin whose `main` is not a native executable is manifest-only: the
//!   loader returns it, but its first lifecycle hook refuses explicitly.
//!   Inter-plugin messages are refused by the trait default.
//! - A sandboxed plugin still runs as the host user with the inherited
//!   environment; the sandbox is process-level and does not drop privileges. On
//!   Windows `NetworkAllowed`, `FilesystemAllowed` and `AllowedPaths` are
//!   advisory (Job Objects cannot restrict network or filesystem access). On
//!   Linux `MaxCPUPercent`, `NetworkAllowed`, `FilesystemAllowed` and
//!   `AllowedPaths` are advisory (no seccomp/cgroup/namespace layer is
//!   installed). On macOS `MaxCPUPercent` is advisory and the `sandbox-exec`
//!   branch was not compiled or executed on the Windows host that authored it.
//!   `PluginPermission` host lists are never consulted by the sandbox. See
//!   `PluginSandbox` for the full per-OS matrix and the remaining limits
//!   (assignment race after `CreateProcess`, `RLIMIT_AS` vs resident memory,
//!   deprecated `sandbox-exec`).
//! - Crash detection is pull-based: a crash is noticed only when `GetState` or
//!   the next `OnLoad`/`OnStart` reads the child, not through a background
//!   watcher, so the manager can report `running: true` until one of those
//!   calls happens. Captured output is an in-memory tail, not a log file; a
//!   plugin that floods stdout has older lines dropped, and stdin is closed.
//! - A plugin is a directory with a `plugin.json` manifest; loose files and
//!   manifests with another name are not discovered.

pub mod MainKind;

pub mod MainKindOf;

pub mod MaxOutputLines;

pub mod MaxOutputLineChars;

pub mod CaptureStream;

pub mod LoadedPlugin;

pub mod PluginLoader;

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	process::Stdio,
	sync::Arc,
};

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::ContractPlugin as Plugin,
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
		},
		Model::PluginDiscoveryResult::ModelPluginDiscoveryResult as PluginDiscoveryResult,
		Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	},
	Result,
	dev_log,
};
