//! # LibraryAir::Logging::LogContext::LogContext::Validate: require non-empty `RequestID`, `TraceID` and `Operation`

impl LogContextLogContext {
	/// Require non-empty `RequestID`, `TraceID` and `Operation`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` for the first empty required field.
	pub fn Validate(&self) -> Result<()> {
		if self.RequestID.is_empty() {
			return Err("RequestID cannot be empty".into());
		}

		if self.TraceID.is_empty() {
			return Err("TraceID cannot be empty".into());
		}

		if self.Operation.is_empty() {
			return Err("Operation cannot be empty".into());
		}

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use crate::{
	Logging::LogContext::LogContext::LogContextLogContext,
	Result,
	Utility::GenerateRequestID,
	dev_log,
};
