//! # LibraryAir::Plugins::Model::PluginMessage::New: create a message with a UUID v4 `id` and the current UTC `timestamp`

impl ModelPluginMessage {
	/// Create a message with a UUID v4 `id` and the current UTC `timestamp`.
	pub fn new(
		from: String,

		to: String,

		action: String,

		data: serde_json::Value,
	) -> Self {
		Self {
			action,

			data,

			from,

			id: Hosted::Identity::UUID::Mint(),

			timestamp: Utc::now(),

			to,
		}
	}
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{Plugins::Model::PluginMessage::ModelPluginMessage, Result};
