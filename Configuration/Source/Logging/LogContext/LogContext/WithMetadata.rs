impl Struct {

	/// Insert one metadata entry, replacing an existing key.
	pub fn WithMetadata(mut self, Key:String, Value:String) -> Self {
		self.Metadata.insert(Key, Value);

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use uuid::Uuid;

use crate::{
	Logging::LogContext::LogContext::Struct,
	Result,
	Utility::GenerateRequestID,
	dev_log,
};
