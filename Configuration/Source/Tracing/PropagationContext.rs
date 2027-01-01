//! # Tracing::PropagationContext: the context carried between services
//!
//! ## Contract
//!
//! - `PropagationContext`: serializable record of `TraceID`, `SpanID`,
//!   `CorrelationID` and optional `ParentSpanID`, renamed to `TraceID`,
//!   `SpanID`, `CorrelationID` and `ParentSpanID` on the wire.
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

#[path = "PropagationContext/PropagationContext.rs"]
pub mod PropagationContext;

#[path = "PropagationContext/SetPropagationContext.rs"]
pub mod SetPropagationContext;

#[path = "PropagationContext/GetPropagationContext.rs"]
pub mod GetPropagationContext;

#[path = "PropagationContext/CreatePropagationContext.rs"]
pub mod CreatePropagationContext;

#[path = "PropagationContext/CreateTraceContextHeader.rs"]
pub mod CreateTraceContextHeader;

use serde::{Deserialize, Serialize};

use crate::{
	Result,
	Tracing::TraceGenerator::TracingTraceGenerator as TraceGenerator,
};
