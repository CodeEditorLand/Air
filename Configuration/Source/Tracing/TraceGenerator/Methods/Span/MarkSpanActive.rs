impl Struct {
	/// Mark a span as active.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn MarkSpanActive(&self, span_id:&str) -> Result<()> {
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

use crate::AirError;
use crate::Result;
use crate::Tracing::SpanStatus::Enum as SpanStatus;
use crate::Tracing::TraceGenerator::Struct;
