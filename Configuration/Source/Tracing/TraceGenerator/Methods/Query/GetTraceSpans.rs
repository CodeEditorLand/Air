//! # LibraryAir::Tracing::TraceGenerator::Methods::Query::GetTraceSpans: get all spans for a trace, or an empty list when none exist

impl TracingTraceGenerator {
	/// Get all spans for a trace, or an empty list when none exist.
	pub async fn GetTraceSpans(
		&self,

		trace_id: &str,
	) -> Result<Vec<TraceSpan>> {
		let mut Spans = Vec::new();

		let _ = self.trace_spans.scan::<String, ()>(.., |_, span| {
			if span.trace_id == trace_id {
				Spans.push(span.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		Ok(Spans)
	}
}

use crate::{
	Result,
	Tracing::{
		TraceGenerator::TracingTraceGenerator,
		TraceSpan::TracingTraceSpan as TraceSpan,
	},
};
