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
//!   environment and its working directory beside the manifest, capturing
//!   stdout/stderr lines into a bounded 200-line / 4096-character-per-line ring
//!   and the `extensions` dev log; `OnStop` and `OnUnload` kill and reap it. A
//!   JavaScript/TypeScript entry (`.js`/`.mjs`/`.cjs`/`.ts`/`.mts`/`.cts`), a
//!   `.wasm` module, a batch file or any other non-executable entry is refused
//!   by `OnLoad`/`OnStart` with `AirError::Plugin` naming the entry, because
//!   Air has no script or WASM plugin runtime.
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
//! - A spawned plugin process is not sandboxed: `PluginSandboxConfig` is stored
//!   and reported but no OS-level memory/CPU/network/filesystem limit is
//!   applied, so a sandbox-enabled plugin still runs with the host user's
//!   rights. `MaxMemoryMb`, `MaxCPUPercent`, `NetworkAllowed`,
//!   `FilesystemAllowed`, `AllowedPaths` and `TimeoutSecs` are advisory; the
//!   only process controls are the inherited environment plus
//!   `AIR_PLUGIN_ID`/`AIR_PLUGIN_MANIFEST`, the working directory beside the
//!   manifest, a null stdin and captured stdout/stderr tails.
//! - Crash detection is pull-based: a crash is noticed only when `GetState` or
//!   the next `OnLoad`/`OnStart` reads the child, not through a background
//!   watcher, so the manager can report `running: true` until one of those
//!   calls happens. Captured output is an in-memory tail, not a log file; a
//!   plugin that floods stdout has older lines dropped, and stdin is closed.
//! - A plugin is a directory with a `plugin.json` manifest; loose files and
//!   manifests with another name are not discovered.

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	process::Stdio,
	sync::Arc,
};

use async_trait::async_trait;

use crate::AirError;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult;
use crate::Plugins::Contract::PluginHooks::Trait as PluginHooks;
use crate::Plugins::Contract::PluginManifest::Struct as PluginManifest;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::dev_log;

pub mod MainKind;

pub mod MainKindOf;

pub mod MaxOutputLines;

pub mod MaxOutputLineChars;

pub mod CaptureStream;

pub mod LoadedPlugin;

pub mod PluginLoader;
