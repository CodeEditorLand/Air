use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::Result;
use crate::Utility::GenerateRequestID;
use crate::dev_log;
use crate::Logging::LogContext::LogContext::Struct;

impl Struct {
	/// Set `UserID`.
	pub fn WithUserID(mut self, UserID:String) -> Self {
		self.UserID = Some(UserID);

		self
	}
}
