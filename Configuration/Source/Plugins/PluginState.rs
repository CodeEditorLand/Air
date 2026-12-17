//! # Air::Plugins::PluginState: plugin lifecycle state
//!
//! ## What this is
//!
//! The serializable plugin state enum with lowercase wire spellings:
//! `Unloaded`, `Loaded`, `Starting`, `Running`, `Stopping`, `Error`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable enum; the plugin host owns
//!   transitions.

use serde::{Deserialize, Serialize};

/// Plugin state tracking
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {
	#[serde(rename = "unloaded")]
	Unloaded,

	#[serde(rename = "loaded")]
	Loaded,

	#[serde(rename = "starting")]
	Starting,

	#[serde(rename = "running")]
	Running,

	#[serde(rename = "stopping")]
	Stopping,

	#[serde(rename = "error")]
	Error,
}
