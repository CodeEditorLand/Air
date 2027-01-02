//! # LibraryAir::Tracing::TraceGenerator::Methods::Query::GetSpan: get a span by ID

impl TracingTraceGenerator {
	/// Get a span by ID.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn GetSpan(&self, span_id: &str) -> Result<TraceSpan> {
		self.trace_spans.read(span_id, |_, span| span.clone()).ok_or_else(
			|| AirError::Internal(format!("Span not found: {}", span_id)),
		)
	}
}

use crate::{
	AirError,
	Result,
	Tracing::{
		TraceGenerator::TracingTraceGenerator,
		TraceSpan::TracingTraceSpan as TraceSpan,
	},
};
