use crate::Tracing::SpanStatus::Enum as SpanStatus;
use crate::Tracing::TraceGenerator::Struct;
use crate::Tracing::TraceStatistics::Struct as TraceStatistics;

impl Struct {
	/// Tally spans by status and count distinct trace ids across the store.
	pub async fn GetStatistics(&self) -> TraceStatistics {
		let mut trace_ids = std::collections::HashSet::new();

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

			total_traces:trace_ids.len() as u64,
		}
	}
}
