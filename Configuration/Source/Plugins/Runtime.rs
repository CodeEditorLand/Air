//! # LibraryAir::Plugins::Runtime: plugin loading and lifecycle runtime
//!
//! ## Contract
//!
//! - `APIVersion`, `EventBus`, `PluginLoader`, `PluginManager`,
//!   `PluginSandbox`, `PluginSandboxConfig` and `PluginSandboxManager`: version
//!   checks, event delivery, discovery/loading, lifecycle authority, OS-level
//!   sandbox enforcement and sandbox configuration.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its runtime
//!   piece.

pub mod APIVersion;

pub mod EventBus;

pub mod PluginLoader;

pub mod PluginManager;

pub mod PluginSandbox;

pub mod PluginSandboxConfig;

pub mod PluginSandboxManager;
