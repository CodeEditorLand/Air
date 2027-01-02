//! # LibraryAir::Tracing::TraceGenerator::Methods::Query::GetTraceMetadata: derive trace metadata from the spans recorded for `<trace_id>`

impl TracingTraceGenerator {
	/// Derive trace metadata from the spans recorded for `<trace_id>`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the trace has no spans or none of them
	/// has `parent_span_id == None`.
	pub async fn GetTraceMetadata(
		&self,

		trace_id: &str,
	) -> Result<TraceMetadata> {
		let trace_spans = self.GetTraceSpans(trace_id).await?;

		if trace_spans.is_empty() {
			return Err(AirError::Internal(format!(
				"Trace not found: {}",
				trace_id
			)));
		}

		let root_span = trace_spans
			.iter()
			.find(|s| s.parent_span_id.is_none())
			.ok_or_else(|| {
				AirError::Internal("No root span found".to_string())
			})?;

		let total_duration_ms =
			trace_spans.iter().filter_map(|s| s.duration_ms).max();

		let status =
			if trace_spans.iter().any(|s| s.status == SpanStatus::Failed) {
				TraceStatus::Failed
			} else if trace_spans.iter().all(|s| {
				s.status == SpanStatus::Completed
					|| s.status == SpanStatus::Failed
			}) {
				TraceStatus::Completed
			} else {
				TraceStatus::InProgress
			};

		Ok(TraceMetadata {
			end_time: trace_spans.iter().filter_map(|s| s.end_time).max(),
			root_operation: root_span.operation_name.clone(),
			root_span_id: root_span.span_id.clone(),
			start_time: root_span.start_time,
			status,
			total_duration_ms,
			total_spans: trace_spans.len(),
			trace_id: trace_id.to_string(),
		})
	}
}

use crate::{
	AirError,
	Result,
	Tracing::{
		SpanStatus::TracingSpanStatus as SpanStatus,
		TraceGenerator::TracingTraceGenerator,
		TraceMetadata::TracingTraceMetadata as TraceMetadata,
		TraceStatus::TracingTraceStatus as TraceStatus,
	},
};
