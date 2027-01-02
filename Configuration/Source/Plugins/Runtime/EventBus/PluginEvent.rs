//! # LibraryAir::Plugins::Runtime::EventBus::PluginEvent: events published through the bus during the plugin lifecycle

/// Events published through the bus during the plugin lifecycle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventBusPluginEvent {
	/// A plugin finished loading (`plugin_id`).
	Loaded { plugin_id: String },

	/// A plugin started (`plugin_id`).
	Started { plugin_id: String },

	/// A plugin stopped (`plugin_id`).
	Stopped { plugin_id: String },

	/// A plugin was unloaded (`plugin_id`).
	Unloaded { plugin_id: String },

	/// A plugin reported an error (`plugin_id`, `error`).
	Error { plugin_id: String, error: String },

	/// One plugin sent an action to another (`from`, `to`, `action`).
	Message { from: String, to: String, action: String },

	/// A plugin's configuration changed (`old`, `new`).
	ConfigChanged { old: serde_json::Value, new: serde_json::Value },
}

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{Result, dev_log};
