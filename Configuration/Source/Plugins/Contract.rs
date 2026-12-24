//! # LibraryAir::Plugins::Contract: the plugin trait and manifest vocabulary
//!
//! ## Contract
//!
//! - `Plugin`, `PluginHooks`, `PluginCapability`, `PluginPermission`,
//!   `PluginDependency`, `PluginManifest` and `PluginMetadata`: the plugin
//!   trait and the vocabulary a plugin declares.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Plugin;

pub mod PluginHooks;

pub mod PluginCapability;

pub mod PluginPermission;

pub mod PluginDependency;

pub mod PluginManifest;

pub mod PluginMetadata;
