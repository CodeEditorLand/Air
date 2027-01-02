//! # LibraryAir::Plugins::Model::PluginMessage::Validate: refuse an empty `id`, `from`, `to` or `action`, and an `action` longer than 100 bytes

impl ModelPluginMessage {
	/// Refuse an empty `id`, `from`, `to` or `action`, and an `action` longer
	/// than 100 bytes.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for the first failed check.
	pub fn validate(&self) -> Result<()> {
		if self.id.is_empty() {
			return Err(crate::AirError::Plugin(
				"Message ID cannot be empty".to_string(),
			));
		}

		if self.from.is_empty() {
			return Err(crate::AirError::Plugin(
				"Message sender cannot be empty".to_string(),
			));
		}

		if self.to.is_empty() {
			return Err(crate::AirError::Plugin(
				"Message recipient cannot be empty".to_string(),
			));
		}

		if self.action.is_empty() {
			return Err(crate::AirError::Plugin(
				"Message action cannot be empty".to_string(),
			));
		}

		if self.action.len() > 100 {
			return Err(crate::AirError::Plugin(
				"Message action too long".to_string(),
			));
		}

		Ok(())
	}
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{Plugins::Model::PluginMessage::ModelPluginMessage, Result};
