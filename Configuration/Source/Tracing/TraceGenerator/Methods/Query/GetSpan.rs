impl Struct {
	/// Get a span by ID.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn GetSpan(&self, span_id:&str) -> Result<TraceSpan> {
		self.trace_spans.read(span_id, |_, span| span.clone()).ok_or_else(
			|| AirError::Internal(format!("Span not found: {}", span_id)),
		)
	}
}

use crate::AirError;
use crate::Result;
use crate::Tracing::TraceGenerator::Struct;
use crate::Tracing::TraceSpan::Struct as TraceSpan;
