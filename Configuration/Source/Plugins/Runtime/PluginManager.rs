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
//!   `OperationTimeout`. A delivered message is appended to `MessageQueue`.
//! - `CheckInterPluginPermission(<Sender>, <Target>, <Message>) -> bool`: reads
//!   the sender's declared permissions from the registry and allows the send
//!   only when an `InterPlugin { plugins, actions }` entry lists `target.id`
//!   (or `"*"`) in `plugins` and `message.action` (or `"*"`) in `actions`; an
//!   unregistered sender or a sender without a matching entry is denied.
//! - `GetMessageQueue() -> Vec<PluginMessage>`: returns a snapshot of the
//!   delivered inter-plugin messages in send order; the history keeps at most
//!   the most recent 1000 messages.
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
//! - Only inter-plugin messaging is permission-enforced. Filesystem, network,
//!   system and custom permissions are validated structurally by
//!   `ValidateCapabilitiesAndPermissions` (malformed or empty grants are
//!   refused, filesystem-write and network requests are logged) but no OS-level
//!   access is denied by this crate.
//! - The sandbox flag is enforced at spawn: `register` computes the effective
//!   config (`plugin.SandboxConfig()` when `EnableSandbox` is true, otherwise
//!   `enabled: false`), refuses a malformed config through
//!   `PluginSandboxConfig::Validate`, installs the effective config on the
//!   plugin through `Plugin::SetSandboxConfig`, and records it. The loader then
//!   applies `PluginSandbox` limits when it spawns the plugin's `main` process:
//!   on Windows memory, CPU rate, timeout and job containment; on Unix
//!   `RLIMIT_AS`, timeout and process-group termination; on macOS also
//!   `NetworkAllowed`, `FilesystemAllowed` and `AllowedPaths` through
//!   `sandbox-exec`. `NetworkAllowed`, `FilesystemAllowed` and `AllowedPaths`
//!   stay advisory on Windows and Linux, `MaxCPUPercent` stays advisory on
//!   Unix, and `PluginPermission` filesystem/network/system/custom grants are
//!   still validated structurally only (inter-plugin messaging is the one
//!   permission enforced by this manager). `SetSandboxEnabled` changes only the
//!   flag for plugins registered afterwards.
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
//!   compatibility and the structural validity of declared permissions, not
//!   dependencies or capability descriptors.
//! - `VersionSatisfies` skips non-numeric components and returns `true` when
//!   every compared component is equal or unparsable.
//! - `CheckDependencies` allows an absent optional dependency; an optional
//!   dependency that is registered must still satisfy `MinVersion` and
//!   `MaxVersion`, but its state is not checked.
//! - `MessageQueue` records successfully delivered messages only (denied or
//!   failed sends are not queued) and drops the oldest entry past 1000.

pub mod New;

pub mod Validate;

pub mod Stop;

pub mod Get;

/// Main plugin manager: registry, lifecycle transitions, validation and
/// message routing.
pub struct RuntimePluginManager {
	/// Registered plugins keyed by plugin id.
	plugins: Arc<BBTreeMap<String, PluginRegistry>>,

	/// Message queue; stored but never read or written.
	MessageQueue: Arc<RwLock<Vec<PluginMessage>>>,

	/// Host Air version used by `CheckAirVersionCompatibility`.
	AirVersion: String,

	/// Whether `register` keeps the plugin's sandbox configuration.
	EnableSandbox: bool,

	/// Timeout for `OnLoad` and `OnStart`.
	StartupTimeout: Duration,

	/// Timeout for `OnStop`, `OnUnload` and `Message`.
	OperationTimeout: Duration,
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::ContractPlugin as Plugin,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
			PluginPermission::ContractPluginPermission as PluginPermission,
		},
		Model::{
			PluginInfo::ModelPluginInfo as PluginInfo,
			PluginMessage::ModelPluginMessage as PluginMessage,
			PluginRegistry::ModelPluginRegistry as PluginRegistry,
			PluginState::ModelPluginState as PluginState,
			PluginValidationResult::ModelPluginValidationResult as PluginValidationResult,
		},
		Runtime::{
			APIVersion::{
				APIVersion::APIVersionAPIVersion as APIVersion,
				APIVersionManager::APIVersionAPIVersionManager as APIVersionManager,
			},
			PluginLoader::PluginLoader::PluginLoaderPluginLoader as PluginLoader,
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
