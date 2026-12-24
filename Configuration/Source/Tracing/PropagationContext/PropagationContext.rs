use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Tracing::TraceGenerator::Struct as TraceGenerator;

/// Trace context propagated across service boundaries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Trace identifier shared by every span of one trace.
	#[serde(rename = "TraceId")]
	pub TraceID:String,

	/// Span identifier of this request's span.
	#[serde(rename = "SpanID")]
	pub SpanID:String,

	/// Correlation identifier minted per request.
	#[serde(rename = "CorrelationId")]
	pub CorrelationID:String,

	/// Parent span identifier, or `None` for a root span.
	#[serde(rename = "ParentSpanId")]
	pub ParentSpanID:Option<String>,
}

thread_local! {

	/// Thread-local slot holding the active propagation context.
	pub static Current: std::cell::RefCell<Option<Struct>> =
		std::cell::RefCell::new(None);
}
