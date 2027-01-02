//! # LibraryAir::Logging::LogContext::LogContext::New: create a context with generated UUID v4 request, trace and span ids, empty metadata and no user or session id

impl LogContextLogContext {
	/// Create a context with generated UUID v4 request, trace and span ids,
	/// empty metadata and no user or session id.
	pub fn New(Operation: impl Into<String>) -> Self {
		let RequestID = crate::Utility::GenerateRequestID();

		let TraceID = crate::Utility::GenerateRequestID();

		let SpanID = Hosted::Identity::UUID::Mint();

		Self {
			Metadata: BBTreeMap::new(),

			Operation: Operation.into(),

			RequestID,

			SessionID: None,

			SpanID,

			TraceID,

			UserID: None,
		}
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
