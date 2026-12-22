//! # LibraryAir::Plugins::PluginMessage: an inter-plugin message
//!
//! ## Contract
//!
//! - `PluginMessage { id, from, to, action, data, timestamp }`: serializable
//!   message with field names as serde keys.
//! - `new(<From>, <To>, <Action>, <Data>) -> Self`: generates a UUID v4 `id`
//!   and sets `timestamp` to now.
//! - `validate(&self) -> Result<()>`: refuses an empty `id`, `from`, `to` or
//!   `action`, and an `action` longer than 100 bytes.
//! - Refuses `<Message>` with an empty id, sender, recipient or action, or an
//!   over-long action, when `validate` returns `AirError::Plugin` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `validate` does not inspect `data` or `timestamp`.
//! - `action` length is measured in bytes.
//! - Nothing here delivers the message; `PluginManager::SendMessage` routes it.

use chrono::{DateTime, Utc};

use serde::{Deserialize, Serialize};

use uuid::Uuid;

use crate::Result;

/// Inter-plugin message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMessage {

	/// Message id; generated as a UUID v4 by `new`.
	pub id:String,

	/// Sender plugin id.
	pub from:String,

	/// Recipient plugin id.
	pub to:String,

	/// Action name; must be non-empty and at most 100 bytes.
	pub action:String,

	/// Action payload; not validated.
	pub data:serde_json::Value,

	/// Creation time in UTC.
	pub timestamp:DateTime<Utc>,
}

impl PluginMessage {

	/// Create a message with a UUID v4 `id` and the current UTC `timestamp`.
	pub fn new(
		from:String,

		to:String,

		action:String,

		data:serde_json::Value,
	) -> Self {
		Self {
			action,

			data,

			from,

			id:Uuid::new_v4().to_string(),

			timestamp:Utc::now(),

			to,
		}
	}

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
