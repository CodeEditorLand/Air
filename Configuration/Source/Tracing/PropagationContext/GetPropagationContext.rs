use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Tracing::TraceGenerator::Struct as TraceGenerator;
use crate::Tracing::PropagationContext::PropagationContext::Struct as PropagationContext;

/// Get a clone of the current thread's propagation context.
pub fn Fn() -> Option<PropagationContext> {
	Current.with(|ctx| ctx.borrow().clone())
}
