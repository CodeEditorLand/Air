//! # Tracing::PropagationContext: the context carried between services
//!
//! ## Contract
//!
//! - `PropagationContext`: serializable record of `TraceID`, `SpanID`,
//!   `CorrelationID` and optional `ParentSpanID`, renamed to `TraceId`,
//!   `SpanID`, `CorrelationId` and `ParentSpanId` on the wire.
//! - `SetPropagationContext(context)`: replaces the current thread's context.
//! - `GetPropagationContext() -> Option<PropagationContext>`: clones the
//!   current thread's context.
//! - `CreatePropagationContext(TraceID, ParentSpanID) -> PropagationContext`:
//!   mints a fresh span id and correlation id for the given trace and parent.
//! - `CreateTraceContextHeader(&PropagationContext) -> String`: formats
//!   `traceparent=00-<TraceID>-<SpanID>-01`.
//! - `MUST` keep `ParentSpanID` as an explicit `Option`, so `None` marks a root
//!   span and a dropped parent is distinguishable from one never set.
//!
//! ## Limits
//!
//! - The struct fields are public and unvalidated; a caller may construct a
//!   context with empty or malformed ids.
//! - The thread-local `Current` is per thread and is never cleared or
//!   propagated automatically.
//! - `CreateTraceContextHeader` always writes sampled flag `01` and does not
//!   validate id length or hex encoding.
//! - `CreatePropagationContext` is `async` but performs no asynchronous work.

use serde::{Deserialize, Serialize};

use crate::{Result, Tracing::TraceGenerator::TraceGenerator};

/// Trace context propagated across service boundaries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationContext {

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
	static Current: std::cell::RefCell<Option<PropagationContext>> = std::cell::RefCell::new(None);
}

/// Set the propagation context for the current thread.
pub fn SetPropagationContext(context:PropagationContext) {

	Current.with(|ctx| {
		*ctx.borrow_mut() = Some(context);
	});
}

/// Get a clone of the current thread's propagation context.
pub fn GetPropagationContext() -> Option<PropagationContext> {

	Current.with(|ctx| ctx.borrow().clone())
}

/// Create a propagation context for `<TraceID>` with an optional parent span,
/// minting a new span id and correlation id.
pub async fn CreatePropagationContext(
	TraceID:String,

	ParentSpanID:Option<String>,
) -> PropagationContext {

	let SpanID = TraceGenerator::GenerateSpanID();

	let CorrelationID = crate::Utility::GenerateRequestID();

	PropagationContext { CorrelationID, ParentSpanID, SpanID, TraceID }
}

/// Format a W3C `traceparent` header from `<context>`.
pub fn CreateTraceContextHeader(context:&PropagationContext) -> String {

	format!("traceparent=00-{}-{}-01", context.TraceID, context.SpanID)
}
