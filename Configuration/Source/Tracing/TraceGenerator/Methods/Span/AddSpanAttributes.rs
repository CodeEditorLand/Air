impl Struct {
	/// Add multiple attributes to a span after sanitizing them.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn AddSpanAttributes(
		&self,

		span_id:&str,

		attributes:HashMap<String, String>,
	) -> Result<()> {
		let sanitized = self.SanitizeAttributes(attributes);

		match self.trace_spans.update(span_id, |_, span| {
			for (key, value) in sanitized {
				span.attributes.insert(key, value);
			}
		}) {
			Some(()) => Ok(()),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}
}

use std::collections::HashMap;

use crate::AirError;
use crate::Result;
use crate::Tracing::TraceGenerator::Struct;
