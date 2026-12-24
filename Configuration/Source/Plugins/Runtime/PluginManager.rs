//! # LibraryAir::Plugins::Runtime::PluginManager: plugin lifecycle authority
//!
//! ## Contract
//!
//! - `PluginManager { plugins, MessageQueue, AirVersion, EnableSandbox,
//!   StartupTimeout, OperationTimeout }`: registry of registered plugins behind
//!   `Arc<BBTreeMap<..>>`, a message queue, the host Air version, the sandbox
//!   flag and two timeouts (defaults: 30 s startup, 60 s operation).
//! - `register(<Plugin>) -> Result<()>`: validates metadata, Air version, API
//!   version and dependencies, awaits `OnLoad` under `StartupTimeout`, and
//!   stores the plugin as `Loaded`.
//! - `start(<ID>) -> Result<()>`, `stop(<ID>) -> Result<()>`, `load(<ID>) ->
//!   Result<()>` and `unload(<ID>) -> Result<()>`: transition a registered
//!   plugin and await the matching hook; `unload` removes the entry before
//!   `OnUnload`.
//! - `SendMessage(<Message>) -> Result<PluginMessage>`: validates the message,
//!   requires both endpoints to exist and the target to be `Running`, consults
//!   `CheckInterPluginPermission`, and awaits the target's `Message` under
//!   `OperationTimeout`.
//! - `ValidatePluginMetadata`, `CheckAirVersionCompatibility`,
//!   `CheckAPIVersionCompatibility`, `CheckDependencies` and `ValidatePlugin`
//!   report the checks they name; `VersionSatisfies(<Actual>, <Required>) ->
//!   bool` compares dot-separated components.
//! - `CheckAPIVersionCompatibility(<Metadata>) -> Result<()>`: reads the
//!   plugin's target API version from an `api:<major.minor.patch>` entry in
//!   `capabilities` (default `APIVersion::current()`), parses it with
//!   `APIVersion::parse` and accepts it when `APIVersionManager::IsCompatible`
//!   holds against the host API version; refuses an unparsable or incompatible
//!   version with `AirError::Plugin` (mechanism: `Result`).
//! - Refuses a plugin with an empty or over-long id, empty name, version or
//!   author, an unsatisfied `MinAirVersion` or exceeded `MaxAirVersion`, a
//!   missing non-optional dependency, a dependency below `MinVersion`, above
//!   `MaxVersion` or in a state other than `Running`/`Loaded`, or an `OnLoad`
//!   error or timeout, when `register` returns `AirError::Plugin` (mechanism:
//!   `Result`).
//! - Refuses an unknown plugin id in `start`, `stop`, `load`, `unload`,
//!   `SendMessage`, `GetPluginState` and `GetPluginPermissions`, and returns
//!   hook errors and timeouts as `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Permissions are not enforced: `ValidateCapabilitiesAndPermissions` only
//!   logs warnings and returns `Ok(())`, and `CheckInterPluginPermission`
//!   always returns `true`.
//! - The sandbox flag is not enforced: `EnableSandbox` selects the stored
//!   `SandboxConfig` and a log line; no isolation is applied. Every
//!   `PluginSandboxConfig` field (`MaxMemoryMb`, `MaxCPUPercent`,
//!   `NetworkAllowed`, `FilesystemAllowed`, `AllowedPaths`, `TimeoutSecs`) is
//!   advisory: `register` logs a warning that the limits are not enforced, and
//!   `start` logs that it starts with an advisory sandbox config. A real
//!   sandbox would need OS-specific primitives (Job Objects on Windows,
//!   seccomp/cgroups on Linux, `sandbox-exec` on macOS), which this crate does
//!   not link.
//! - A spawned plugin child is monitored only through `LoadedPlugin::GetState`
//!   (`running`, `lastExit`, captured `output` tail) and the next
//!   `OnStart`/`OnLoad`; the manager has no background watcher, so a crashed
//!   child leaves the registry state `Running` until one of those calls
//!   observes the exit.
//! - `DiscoverPlugins` delegates to `PluginLoader::DiscoverInPath` and
//!   `LoadFromManifest` parses the manifest and returns its plugin id.
//! - A plugin declares its API version only through an `api:<version>`
//!   capability entry; there is no dedicated metadata field, so a plugin with
//!   no such entry is assumed to target `APIVersion::current()`.
//!   `APIVersion::IsCompatible` ignores patch and pre-release, so the check
//!   decides on major and minor alone.
//! - `StartAll` and `StopAll` log per-plugin failures and always return
//!   `Ok(())`; `StopAll` reverses the map scan order, not a dependency order.
//! - `ValidatePlugin` checks metadata, Air version and API version
//!   compatibility, not dependencies or capabilities.
//! - `VersionSatisfies` skips non-numeric components and returns `true` when
//!   every compared component is equal or unparsable.
//! - `CheckDependencies` skips optional dependencies, so their `MinVersion` and
//!   `MaxVersion` are not checked.
//! - `MessageQueue` is stored and never read or written.

pub mod New;

pub mod Validate;

pub mod Stop;

pub mod Get;

/// Main plugin manager: registry, lifecycle transitions, validation and
/// message routing.
pub struct Struct {
	/// Registered plugins keyed by plugin id.
	plugins:Arc<BBTreeMap<String, PluginRegistry>>,

	/// Message queue; stored but never read or written.
	MessageQueue:Arc<RwLock<Vec<PluginMessage>>>,

	/// Host Air version used by `CheckAirVersionCompatibility`.
	AirVersion:String,

	/// Whether `register` keeps the plugin's sandbox configuration.
	EnableSandbox:bool,

	/// Timeout for `OnLoad` and `OnStart`.
	StartupTimeout:Duration,

	/// Timeout for `OnStop`, `OnUnload` and `Message`.
	OperationTimeout:Duration,
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::AirError;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
use crate::Plugins::Runtime::APIVersion::APIVersionManager::Struct as APIVersionManager;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Model::PluginInfo::Struct as PluginInfo;
use crate::Plugins::Runtime::PluginLoader::PluginLoader::Struct as PluginLoader;
use crate::Plugins::Contract::PluginManifest::Struct as PluginManifest;
use crate::Plugins::Model::PluginMessage::Struct as PluginMessage;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Contract::PluginPermission::Enum as PluginPermission;
use crate::Plugins::Model::PluginRegistry::Struct as PluginRegistry;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Plugins::Model::PluginState::Enum as PluginState;
use crate::Plugins::Model::PluginValidationResult::Enum as PluginValidationResult;
use crate::Result;
use crate::dev_log;
