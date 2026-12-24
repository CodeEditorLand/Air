/// Clear the current thread's log context.
pub fn Fn() {
	Current.with(|Context| {
		*Context.borrow_mut() = None;
	});
}

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::Result;
use crate::Utility::GenerateRequestID;
use crate::dev_log;
use crate::Logging::LogContext::LogContext::Current;
