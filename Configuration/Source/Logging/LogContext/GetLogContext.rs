/// Clone and return the current thread's log context, if set.
pub fn Fn() -> Option<LogContext> {

	Current.with(|Context| Context.borrow().clone())
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use uuid::Uuid;

use crate::{
	Logging::LogContext::LogContext::{Current, Struct as LogContext},
	Result,
	Utility::GenerateRequestID,
	dev_log,
};
