impl Struct {

	/// Set `SessionID`.
	pub fn WithSessionID(mut self, SessionID:String) -> Self {
		self.SessionID = Some(SessionID);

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
