//! # Tracing::PropagationContext: the context carried between services
//!
//! ## What this is
//!
//! The trace id, span id, correlation id and optional parent span that travel
//! with a request across service boundaries.
//!
//! ## What it refuses
//!
//! - A context without a correlation id: the id is minted here, so a request
//!   can be followed across services even when its trace was sampled out.
//! - A lost parent: `ParentSpanID` is optional and explicit, so a root span is
//!   distinguishable from one whose parent was dropped.

use serde::{Deserialize, Serialize};

use crate::{Result, Tracing::TraceGenerator::TraceGenerator};

/// Context propagation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationContext {
	#[serde(rename = "TraceId")]
	pub TraceID:String,

	#[serde(rename = "SpanId")]
	pub SpanID:String,

	#[serde(rename = "CorrelationId")]
	pub CorrelationID:String,

	#[serde(rename = "ParentSpanId")]
	pub ParentSpanID:Option<String>,
}

thread_local! {

	static PROPAGATION_CONTEXT: std::cell::RefCell<Option<PropagationContext>> = std::cell::RefCell::new(None);
}

/// Set the propagation context for the current thread
pub fn set_propagation_context(context:PropagationContext) {
	PROPAGATION_CONTEXT.with(|ctx| {
		*ctx.borrow_mut() = Some(context);
	});
}

/// Get the current propagation context
pub fn get_propagation_context() -> Option<PropagationContext> {
	PROPAGATION_CONTEXT.with(|ctx| ctx.borrow().clone())
}

/// Create a propagation context from a trace span
pub async fn create_propagation_context(
	TraceID:String,

	ParentSpanID:Option<String>,
) -> PropagationContext {
	let SpanID = TraceGenerator::generate_span_id();

	let CorrelationID = crate::Utility::GenerateRequestID();

	PropagationContext { TraceID, SpanID, CorrelationID, ParentSpanID }
}

/// Create a W3C trace context header from propagation context
pub fn create_trace_context_header(context:&PropagationContext) -> String {
	format!("traceparent=00-{}-{}-01", context.TraceID, context.SpanID)
}
