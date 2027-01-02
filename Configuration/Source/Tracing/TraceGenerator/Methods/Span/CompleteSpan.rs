//! # LibraryAir::Tracing::TraceGenerator::Methods::Span::CompleteSpan: complete a span, recording `<error>` and marking it `Failed` when present, and return its duration in milliseconds

impl TracingTraceGenerator {
	/// Complete a span, recording `<error>` and marking it `Failed` when
	/// present, and return its duration in milliseconds.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn CompleteSpan(
		&self,

		span_id: &str,

		error: Option<String>,
	) -> Result<u64> {
		let Now = crate::Utility::CurrentTimestamp();

		match self.trace_spans.update(span_id, |_, span| {
			span.end_time = Some(Now);

			span.duration_ms = Some(Now.saturating_sub(span.start_time));

			span.status = if error.is_some() {
				SpanStatus::Failed
			} else {
				SpanStatus::Completed
			};

			span.error = error.map(|e| self.SanitizeErrorMessage(&e));

			span.duration_ms.unwrap_or(0)
		}) {
			Some(Duration) => Ok(Duration),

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
