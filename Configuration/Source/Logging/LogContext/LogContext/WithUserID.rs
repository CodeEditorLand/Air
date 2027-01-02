//! # LibraryAir::Logging::LogContext::LogContext::WithUserID: set `UserID`

impl LogContextLogContext {
	/// Set `UserID`.
	pub fn WithUserID(mut self, UserID: String) -> Self {
		self.UserID = Some(UserID);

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
