//! # LibraryAir::Tracing::TraceGenerator::Methods::Span::CreateSpan: create a new trace span in `Started` state

impl TracingTraceGenerator {
	/// Create a new trace span in `Started` state.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the trace already holds
	/// `max_spans_per_trace` spans.
	pub async fn CreateSpan(
		&self,

		trace_id: String,

		operation_name: impl Into<String>,

		parent_span_id: Option<String>,

		attributes: Option<BBTreeMap<String, String>>,
	) -> Result<TraceSpan> {
		let span_id = Self::GenerateSpanID();

		let operation_name = operation_name.into();

		let span = TraceSpan {
			attributes: A!(attributes |> Default),

			duration_ms: None,

			end_time: None,

			error: None,

			Events: Vec::new(),

			operation_name: operation_name.clone(),

			parent_span_id: parent_span_id.clone(),

			span_id: span_id.clone(),

			start_time: crate::Utility::CurrentTimestamp(),

			status: SpanStatus::Started,

			trace_id: trace_id.clone(),
		};

		let mut trace_span_count = 0usize;

		let _ = self.trace_spans.scan::<String, ()>(.., |_, s| {
			if s.trace_id == trace_id {
				trace_span_count += 1;
			}

			std::ops::ControlFlow::Continue(())
		});

		let config = self.sampling_config.read().await;

		if trace_span_count >= config.max_spans_per_trace {
			dev_log!(
				"air",
				"warn: [Tracing] Trace {} exceeds max spans ({}), dropping \
				 span {}",
				trace_id,
				config.max_spans_per_trace,
				span_id
			);

			return Err(AirError::Internal(
				"Max spans per trace exceeded".to_string(),
			));
		}

		drop(config);

		let _ = self.trace_spans.insert(span_id.clone(), span.clone());

		Ok(span)
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	AirError,
	Result,
	Tracing::{
		SpanStatus::TracingSpanStatus as SpanStatus,
		TraceGenerator::TracingTraceGenerator,
		TraceSpan::TracingTraceSpan as TraceSpan,
	},
	dev_log,
};
