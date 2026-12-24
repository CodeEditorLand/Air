impl Struct {
	/// Refuse an empty or unknown `Level`, an empty `Message`, or a
	/// `Message` longer than 10000 bytes.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` for the first failed check.
	pub fn Validate(&self) -> Result<()> {
		if self.Level.is_empty() {
			return Err("log level cannot be empty".into());
		}

		if self.Message.is_empty() {
			return Err("log message cannot be empty".into());
		}

		if !["TRACE", "DEBUG", "INFO", "WARN", "ERROR"]
			.contains(&self.Level.as_str())
		{
			return Err(format!("invalid log level: {}", self.Level).into());
		}

		if self.Message.len() > 10000 {
			// 10000 bytes
			return Err("log message too large".into());
		}

		Ok(())
	}
}

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Result;
use crate::dev_log;
use crate::Logging::StructuredLogEntry::Struct;
