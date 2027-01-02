//! # LibraryAir::Logging::LogContext::LogContext::WithSessionID: set `SessionID`

impl LogContextLogContext {
	/// Set `SessionID`.
	pub fn WithSessionID(mut self, SessionID: String) -> Self {
		self.SessionID = Some(SessionID);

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
