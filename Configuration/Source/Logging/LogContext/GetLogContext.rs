//! # LibraryAir::Logging::LogContext::GetLogContext: clone and return the current thread's log context, if set

/// Clone and return the current thread's log context, if set.
pub fn Fn() -> Option<LogContext> {
	Current.with(|Context| Context.borrow().clone())
}

use serde::{Deserialize, Serialize};

use crate::{
	Logging::LogContext::LogContext::{
		Current,
		LogContextLogContext as LogContext,
	},
	Result,
	Utility::GenerateRequestID,
	dev_log,
};
