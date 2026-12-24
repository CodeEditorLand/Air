impl Struct {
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
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::Result;
use crate::Plugins::Model::PluginMessage::Struct;
