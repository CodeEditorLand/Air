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
//! - The registry is advisory: a stored config is reported by
//!   `Plugin::SandboxConfig` and `PluginManager`, but nothing in Air enforces
//!   its memory, CPU, network, filesystem, allowed-path or timeout limits.

pub mod New;

pub mod Remove;

/// Registry of per-plugin sandbox configurations.
pub struct Struct {
	/// Configurations keyed by plugin id.
	sandboxes:Arc<BBTreeMap<String, PluginSandboxConfig>>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig,
	Result,
};
