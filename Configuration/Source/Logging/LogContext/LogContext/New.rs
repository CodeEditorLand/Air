use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::Result;
use crate::Utility::GenerateRequestID;
use crate::dev_log;
use crate::Logging::LogContext::LogContext::Struct;

impl Struct {
	/// Create a context with generated UUID v4 request, trace and span ids,
	/// empty metadata and no user or session id.
	pub fn New(Operation:impl Into<String>) -> Self {
		let RequestID = crate::Utility::GenerateRequestID();

		let TraceID = crate::Utility::GenerateRequestID();

		let SpanID = uuid::Uuid::new_v4().to_string();

		Self {
			Metadata:HashMap::new(),

			Operation:Operation.into(),

			RequestID,

			SessionID:None,

			SpanID,

			TraceID,

			UserID:None,
		}
	}
}
