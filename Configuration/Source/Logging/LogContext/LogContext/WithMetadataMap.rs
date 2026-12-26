impl Struct {

	/// Extend metadata with all entries from `Metadata`.
	pub fn WithMetadataMap(mut self, Metadata:HashMap<String, String>) -> Self {
		self.Metadata.extend(Metadata);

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
