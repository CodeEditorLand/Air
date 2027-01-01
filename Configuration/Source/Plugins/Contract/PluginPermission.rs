//! # LibraryAir::Plugins::Contract::PluginPermission: plugin permission variants
//!
//! ## Contract
//!
//! - `ContractPluginPermission`: serializable permission with variants
//!   `Filesystem { read, write, paths }`, `Network { outbound, inbound, hosts
//!   }`, `System { cpu, memory }`, `InterPlugin { plugins, actions }` and
//!   `Custom(String)`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the plugin host owns enforcement
//!   and validation.
//! - The enum stores whatever it is given; `PluginManager::
//!   ValidateCapabilitiesAndPermissions` refuses grants that allow nothing or
//!   carry empty, NUL-bearing or `..`-bearing entries.
//! - Permission declarations are structural only: `InterPlugin` is enforced by
//!   `PluginManager::CheckInterPluginPermission`, while `Filesystem`,
//!   `Network`, `System` and `Custom` are not consulted by the OS sandbox.
//!   `PluginSandbox` enforces the coarser `PluginSandboxConfig` fields
//!   (`NetworkAllowed`, `FilesystemAllowed`, `AllowedPaths`) on macOS and the
//!   resource limits on Windows/Unix; host lists and per-permission flags
//!   remain advisory on every platform.

/// Plugin permission.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ContractPluginPermission {
	/// Filesystem access with `read`, `write` flags and an allowed `paths`
	/// list.
	Filesystem { read: bool, write: bool, paths: Vec<String> },

	/// Network access with `outbound`, `inbound` flags and an allowed
	/// `hosts` list.
	Network { outbound: bool, inbound: bool, hosts: Vec<String> },

	/// System resource access with `cpu` and `memory` flags.
	System { cpu: bool, memory: bool },

	/// Inter-plugin access to listed `plugins` for listed `actions`.
	InterPlugin { plugins: Vec<String>, actions: Vec<String> },

	/// Custom permission named by the wrapped string.
	Custom(String),
}

use serde::{Deserialize, Serialize};
