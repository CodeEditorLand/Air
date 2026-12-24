//! # LibraryAir::Plugins::Model: plugin discovery and state records
//!
//! ## Contract
//!
//! - `PluginDiscoveryResult`, `PluginInfo`, `PluginMessage`, `PluginState`,
//!   `PluginValidationResult` and `PluginRegistry`: the records the plugin
//!   runtime reads and writes.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its record.

pub mod PluginDiscoveryResult;

pub mod PluginInfo;

pub mod PluginMessage;

pub mod PluginState;

pub mod PluginValidationResult;

pub mod PluginRegistry;
