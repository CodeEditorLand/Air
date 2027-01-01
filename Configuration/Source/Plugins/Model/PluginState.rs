//! # LibraryAir::Plugins::Model::PluginState: plugin lifecycle state
//!
//! ## Contract
//!
//! - `Enum { Unloaded, Loaded, Starting, Running, Stopping, Error }`:
//!   serializable lifecycle state; each variant serializes as its lowercase
//!   name (`unloaded`, `loaded`, `starting`, `running`, `stopping`, `error`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the plugin host owns transitions.
//! - No transition rules are encoded; every variant is constructible directly.

/// Plugin lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelPluginState {

	/// Plugin is not loaded.
	#[serde(rename = "unloaded")]
	Unloaded,

	/// Plugin is loaded but not started.
	#[serde(rename = "loaded")]
	Loaded,

	/// Plugin is starting.
	#[serde(rename = "starting")]
	Starting,

	/// Plugin is running.
	#[serde(rename = "running")]
	Running,

	/// Plugin is stopping.
	#[serde(rename = "stopping")]
	Stopping,

	/// Plugin encountered an error.
	#[serde(rename = "error")]
	Error,
}

use serde::{Deserialize, Serialize};
