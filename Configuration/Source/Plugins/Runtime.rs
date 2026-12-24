//! # LibraryAir::Plugins::Runtime: plugin loading and lifecycle runtime
//!
//! ## Contract
//!
//! - `APIVersion`, `EventBus`, `PluginLoader`, `PluginManager`,
//!   `PluginSandboxConfig` and `PluginSandboxManager`: version checks, event
//!   delivery, discovery/loading, lifecycle authority and sandboxing.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its runtime
//!   piece.

pub mod APIVersion;

pub mod EventBus;

pub mod PluginLoader;

pub mod PluginManager;

pub mod PluginSandboxConfig;

pub mod PluginSandboxManager;
