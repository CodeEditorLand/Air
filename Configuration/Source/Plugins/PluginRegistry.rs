//! # Air::Plugins::PluginRegistry: one registered plugin
//!
//! ## What this is
//!
//! The registry entry wrapping a plugin: shared plugin trait object, state,
//! start/load timestamps, optional error and sandbox configuration.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a registry entry; the registry owns lifecycle
//!   transitions.

use std::sync::Arc;

use chrono::{DateTime, Utc};

use crate::Plugins::{
	Plugin::Trait as Plugin,
	PluginSandboxConfig::PluginSandboxConfig,
	PluginState::Enum as PluginState,
};

/// Plugin registry entry
pub struct Struct {
	pub plugin:Arc<Box<dyn Plugin>>,

	pub state:PluginState,

	pub StartedAt:Option<DateTime<Utc>>,

	pub LoadedAt:Option<DateTime<Utc>>,

	pub error:Option<String>,

	pub sandbox:PluginSandboxConfig,
}
