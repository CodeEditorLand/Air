//! # LibraryAir::Plugins::Model::PluginRegistry: one registered plugin
//!
//! ## Contract
//!
//! - `Struct { plugin, state, StartedAt, LoadedAt, error, sandbox }`: registry
//!   entry wrapping a shared plugin trait object with its state, start/load
//!   timestamps, optional error and sandbox configuration.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `PluginManager` owns lifecycle
//!   transitions and is the only writer of `state`, `StartedAt`, `LoadedAt` and
//!   `error`.
//! - The `sandbox` configuration is stored but not enforced here; the loader
//!   applies the effective config (installed by `PluginManager::register`
//!   through `Plugin::SetSandboxConfig`) when it spawns the plugin's `main`
//!   process.

/// Plugin registry entry.
pub struct ModelPluginRegistry {
	/// Shared plugin instance.
	pub plugin: Arc<Box<dyn Plugin>>,

	/// Current lifecycle state.
	pub state: PluginState,

	/// Time the plugin was last started; `None` when stopped.
	pub StartedAt: Option<DateTime<Utc>>,

	/// Time the plugin was last loaded.
	pub LoadedAt: Option<DateTime<Utc>>,

	/// Last recorded error, if any.
	pub error: Option<String>,

	/// Sandbox configuration chosen at registration.
	pub sandbox: PluginSandboxConfig,
}

use std::sync::Arc;

use chrono::{DateTime, Utc};

use crate::Plugins::{
	Contract::Plugin::ContractPlugin as Plugin,
	Model::PluginState::ModelPluginState as PluginState,
	Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
};
