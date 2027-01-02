//! # LibraryAir::Tracing::TraceGenerator::Methods::Span::AddSpanEvent: add an event to a span

impl TracingTraceGenerator {
	/// Add an event to a span.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn AddSpanEvent(
		&self,

		span_id: &str,

		event_name: impl Into<String>,

		attributes: BBTreeMap<String, String>,
	) -> Result<()> {
		let event = SpanEvent {
			attributes: self.SanitizeAttributes(attributes),

			name: event_name.into(),

			timestamp: crate::Utility::CurrentTimestamp(),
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

use bbtree::unsync::BBTreeMap;

use crate::{
	AirError,
	Result,
	Tracing::{
		SpanEvent::TracingSpanEvent as SpanEvent,
		TraceGenerator::TracingTraceGenerator,
	},
};
