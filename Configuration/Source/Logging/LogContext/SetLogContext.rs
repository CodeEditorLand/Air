/// Validate and store `Context` as the current thread's log context; log an
/// error and leave the context unchanged when validation fails.
pub fn Fn(Context:LogContext) {

	match Context.Validate() {
		Err(e) => {
			dev_log!(
				"air",

				"error: [Logging] Invalid log context provided: {:?}",

				e
			);

			return;
		},

		Ok(_) => {},
	}

	Current.with(|ctx| {
		*ctx.borrow_mut() = Some(Context);
	});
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
