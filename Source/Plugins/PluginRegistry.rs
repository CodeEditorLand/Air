//! Plugin registry entry: wraps a Plugin with state, timestamps, and sandbox
//! config.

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
