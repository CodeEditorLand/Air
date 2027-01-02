//! # Tracing::PropagationContext::CreateTraceContextHeader: format a W3C `traceparent` header from `<context>`

/// Format a W3C `traceparent` header from `<context>`.
pub fn Fn(context: &PropagationContext) -> String {
	format!("traceparent=00-{}-{}-01", context.TraceID, context.SpanID)
}

use serde::{Deserialize, Serialize};

use crate::{
	Result,
	Tracing::{
		PropagationContext::PropagationContext::PropagationContextPropagationContext as PropagationContext,
		TraceGenerator::TracingTraceGenerator as TraceGenerator,
	},
};
