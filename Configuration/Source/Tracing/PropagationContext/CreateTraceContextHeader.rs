use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Tracing::TraceGenerator::Struct as TraceGenerator;
use crate::Tracing::PropagationContext::PropagationContext::Struct as PropagationContext;

/// Format a W3C `traceparent` header from `<context>`.
pub fn Fn(context:&PropagationContext) -> String {
	format!("traceparent=00-{}-{}-01", context.TraceID, context.SpanID)
}
