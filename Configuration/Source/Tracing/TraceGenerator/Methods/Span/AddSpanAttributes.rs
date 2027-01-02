//! # LibraryAir::Tracing::TraceGenerator::Methods::Span::AddSpanAttributes: add multiple attributes to a span after sanitizing them

impl TracingTraceGenerator {
	/// Add multiple attributes to a span after sanitizing them.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn AddSpanAttributes(
		&self,

		span_id: &str,

		attributes: BBTreeMap<String, String>,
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

use bbtree::unsync::BBTreeMap;

use crate::{AirError, Result, Tracing::TraceGenerator::TracingTraceGenerator};
