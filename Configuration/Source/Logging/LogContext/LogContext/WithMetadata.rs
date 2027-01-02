//! # LibraryAir::Logging::LogContext::LogContext::WithMetadata: insert one metadata entry, replacing an existing key

impl LogContextLogContext {
	/// Insert one metadata entry, replacing an existing key.
	pub fn WithMetadata(mut self, Key: String, Value: String) -> Self {
		self.Metadata.insert(Key, Value);

		self
	}
}

use serde::{Deserialize, Serialize};

use crate::{
	Logging::LogContext::LogContext::LogContextLogContext,
	Result,
	Utility::GenerateRequestID,
	dev_log,
};
