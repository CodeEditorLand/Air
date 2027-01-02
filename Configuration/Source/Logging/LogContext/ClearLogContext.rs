//! # LibraryAir::Logging::LogContext::ClearLogContext: clear the current thread's log context

/// Clear the current thread's log context.
pub fn Fn() {
	Current.with(|Context| {
		*Context.borrow_mut() = None;
	});
}

use serde::{Deserialize, Serialize};

use crate::{
	Logging::LogContext::LogContext::Current,
	Result,
	Utility::GenerateRequestID,
	dev_log,
};
