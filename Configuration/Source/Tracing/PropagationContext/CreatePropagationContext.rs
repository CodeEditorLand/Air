/// Create a propagation context for `<TraceID>` with an optional parent span,
/// minting a new span id and correlation id.
pub async fn Fn(
	TraceID:String,

	ParentSpanID:Option<String>,
) -> PropagationContext {
	let SpanID = TraceGenerator::GenerateSpanID();

	PropagationContext {
		CorrelationID:crate::Utility::GenerateRequestID(),

		ParentSpanID,

		SpanID,

		TraceID,
	}
}

use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Tracing::TraceGenerator::Struct as TraceGenerator;
use crate::Tracing::PropagationContext::PropagationContext::Struct as PropagationContext;
