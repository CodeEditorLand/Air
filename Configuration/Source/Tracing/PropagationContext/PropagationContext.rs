//! # Tracing::PropagationContext::PropagationContext: trace context propagated across service boundaries

/// Trace context propagated across service boundaries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationContextPropagationContext {
	/// Trace identifier shared by every span of one trace.
	#[serde(rename = "TraceID")]
	pub TraceID: String,

	/// Span identifier of this request's span.
	#[serde(rename = "SpanID")]
	pub SpanID: String,

	/// Correlation identifier minted per request.
	#[serde(rename = "CorrelationID")]
	pub CorrelationID: String,

	/// Parent span identifier, or `None` for a root span.
	#[serde(rename = "ParentSpanID")]
	pub ParentSpanID: Option<String>,
}

thread_local! {

	/// Thread-local slot holding the active propagation context.
	pub static Current: std::cell::RefCell<Option<PropagationContextPropagationContext>> =
		std::cell::RefCell::new(None);
}

use serde::{Deserialize, Serialize};

use crate::{
	Result,
	Tracing::TraceGenerator::TracingTraceGenerator as TraceGenerator,
};
