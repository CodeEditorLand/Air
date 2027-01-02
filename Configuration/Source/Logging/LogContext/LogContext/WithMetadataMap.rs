//! # LibraryAir::Logging::LogContext::LogContext::WithMetadataMap: extend metadata with all entries from `Metadata`

impl LogContextLogContext {
	/// Extend metadata with all entries from `Metadata`.
	pub fn WithMetadataMap(
		mut self,

		Metadata: BBTreeMap<String, String>,
	) -> Self {
		self.Metadata.extend(Metadata);

		self
	}
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::{
	Logging::LogContext::LogContext::LogContextLogContext,
	Result,
	Utility::GenerateRequestID,
	dev_log,
};
