//! # LibraryAir::Plugins::Runtime::PluginSandboxManager: sandbox registry
//!
//! ## Contract
//!
//! - `new() -> Self`: creates an empty sandbox map.
//! - `CreateSandbox(<PluginID>, <Config>) -> Result<()>`: stores the config
//!   under the plugin id, replacing any existing entry, after validating the
//!   plugin id and the config with `PluginSandboxConfig::Validate`.
//! - `GetSandbox(<PluginID>) -> Option<PluginSandboxConfig>`: returns a clone
//!   of the stored config, or `None` when absent.
//! - `RemoveSandbox(<PluginID>)`: removes the entry; absent ids are ignored.
//! - `IsSandboxed(<PluginID>) -> bool`: the stored config's `enabled` flag, or
//!   `false` when absent.
//! - `MUST NOT` enforce any sandbox limit; the manager only stores configs.
//!
//! ## Limits
//!
//! - `CreateSandbox` is the only fallible method: it returns `AirError::Plugin`
//!   for an empty plugin id or an invalid config and leaves the registry
//!   unchanged; `RemoveSandbox` and `IsSandboxed` accept any id.
//! - `IsSandboxed` tests the `enabled` flag, not whether a process is running.
//! - The async methods perform no `.await`.
//! - The registry only stores configs: `CreateSandbox` does not feed
//!   `PluginLoader::LoadedPlugin::Spawn`. Enforcement uses the effective config
//!   attached to the plugin (its manifest's `sandbox` section or the host
//!   config installed through `Plugin::SetSandboxConfig` by
//!   `PluginManager::register`), which `PluginSandbox` applies at spawn. A
//!   config stored only in this registry has no effect until it is installed on
//!   a plugin.

pub mod New;

pub mod Remove;

/// Registry of per-plugin sandbox configurations.
pub struct RuntimePluginSandboxManager {
	/// Configurations keyed by plugin id.
	sandboxes: Arc<BBTreeMap<String, PluginSandboxConfig>>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	Plugins::Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	Result,
};
