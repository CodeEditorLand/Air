use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::Result;
use crate::Utility::GenerateRequestID;
use crate::dev_log;
use crate::Logging::LogContext::LogContext::Struct as LogContext;
use crate::Logging::LogContext::LogContext::Current;

/// Clone and return the current thread's log context, if set.
pub fn Fn() -> Option<LogContext> {
	Current.with(|Context| Context.borrow().clone())
}
