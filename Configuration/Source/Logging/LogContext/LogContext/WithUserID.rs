impl Struct {

	/// Set `UserID`.
	pub fn WithUserID(mut self, UserID:String) -> Self {
		self.UserID = Some(UserID);

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{
	Logging::LogContext::LogContext::Struct,
	Result,
	Utility::GenerateRequestID,
	dev_log,
};
