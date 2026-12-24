//! # LibraryAir::Plugins::Model::PluginInfo: a listed plugin
//!
//! ## Contract
//!
//! - `Struct { id, metadata, state, UptimeSecs, error }`: serializable listing
//!   entry, with field names as serde keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `PluginManager::ListPlugins`
//!   fills the entry and owns state.
//! - `UptimeSecs` is 0 for a plugin that has never been started.

use serde::{Deserialize, Serialize};

use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Model::PluginState::Enum as PluginState;

/// Plugin information for listing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Plugin id.
	pub id:String,

	/// Plugin metadata.
	pub metadata:PluginMetadata,

	/// Current lifecycle state.
	pub state:PluginState,

	/// Seconds since the plugin started; 0 when never started.
	pub UptimeSecs:u64,

	/// Last recorded error, if any.
	pub error:Option<String>,
}
