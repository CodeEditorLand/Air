impl Struct {
	/// Add an event to a span.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn AddSpanEvent(
		&self,

		span_id:&str,

		event_name:impl Into<String>,

		attributes:HashMap<String, String>,
	) -> Result<()> {
		let event = SpanEvent {
			attributes:self.SanitizeAttributes(attributes),

			name:event_name.into(),

			timestamp:crate::Utility::CurrentTimestamp(),
		};

		match self.trace_spans.update(span_id, |_, span| {
			span.Events.push(event);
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
use crate::Tracing::SpanEvent::Struct as SpanEvent;
use crate::Tracing::TraceGenerator::Struct;
