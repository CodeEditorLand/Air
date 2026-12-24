impl Struct {
	/// Require non-empty `RequestID`, `TraceID` and `Operation`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` for the first empty required field.
	pub fn Validate(&self) -> Result<()> {
		if self.RequestID.is_empty() {
			return Err("RequestId cannot be empty".into());
		}

		if self.TraceID.is_empty() {
			return Err("TraceId cannot be empty".into());
		}

		if self.Operation.is_empty() {
			return Err("Operation cannot be empty".into());
		}

		Ok(())
	}
}

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::Result;
use crate::Utility::GenerateRequestID;
use crate::dev_log;
use crate::Logging::LogContext::LogContext::Struct;
