//! # LibraryAir::Plugins::Model::PluginMessage: an inter-plugin message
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

pub mod New;

pub mod Validate;

/// Inter-plugin message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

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

use chrono::{DateTime, Utc};

use serde::{Deserialize, Serialize};

use uuid::Uuid;

use crate::Result;
