//! # LibraryAir::Tracing::TraceGenerator::Methods::Query::GetStatistics: tally spans by status and count distinct trace ids across the store

impl TracingTraceGenerator {
	/// Tally spans by status and count distinct trace ids across the store.
	pub async fn GetStatistics(&self) -> TraceStatistics {
		let mut trace_ids = bbtree::unsync::BBTreeSet::new();

		let mut total_spans = 0u64;

		let mut completed_spans = 0u64;

		let mut failed_spans = 0u64;

		let mut in_progress_spans = 0u64;

		let _ = self.trace_spans.scan::<String, ()>(.., |_, s| {
			total_spans += 1;

			trace_ids.insert(s.trace_id.clone());

			match s.status {
				SpanStatus::Completed => completed_spans += 1,

				SpanStatus::Failed => failed_spans += 1,

				SpanStatus::Started | SpanStatus::Active => {
					in_progress_spans += 1
				},

				SpanStatus::Cancelled => {},
			}

			std::ops::ControlFlow::Continue(())
		});

		TraceStatistics {
			completed_spans,

			failed_spans,

			in_progress_spans,

			total_spans,

			total_traces: trace_ids.len() as u64,
		}
	}
}

use crate::Tracing::{
	SpanStatus::TracingSpanStatus as SpanStatus,
	TraceGenerator::TracingTraceGenerator,
	TraceStatistics::TracingTraceStatistics as TraceStatistics,
};
