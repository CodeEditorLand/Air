//! # Tracing::PropagationContext::CreatePropagationContext: create a propagation context for `<TraceID>` with an optional parent span, minting a new span id and correlation id

/// Create a propagation context for `<TraceID>` with an optional parent span,
/// minting a new span id and correlation id.
pub async fn Fn(
	TraceID: String,

	ParentSpanID: Option<String>,
) -> PropagationContext {
	let SpanID = TraceGenerator::GenerateSpanID();

	PropagationContext {
		CorrelationID: crate::Utility::GenerateRequestID(),

		ParentSpanID,

		SpanID,

		TraceID,
	}
}

use serde::{Deserialize, Serialize};

use crate::{
	Result,
	Tracing::{
		PropagationContext::PropagationContext::PropagationContextPropagationContext as PropagationContext,
		TraceGenerator::TracingTraceGenerator as TraceGenerator,
	},
};
