//! # LibraryAir::Tracing::TraceGenerator::Methods::Span::MarkSpanActive: mark a span as active

impl TracingTraceGenerator {
	/// Mark a span as active.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn MarkSpanActive(&self, span_id: &str) -> Result<()> {
		match self.trace_spans.update(span_id, |_, span| {
			span.status = SpanStatus::Active;
		}) {
			Some(()) => Ok(()),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}
}

use crate::{
	AirError,
	Result,
	Tracing::{
		SpanStatus::TracingSpanStatus as SpanStatus,
		TraceGenerator::TracingTraceGenerator,
	},
};
