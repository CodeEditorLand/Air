//! # Tracing::PropagationContext::GetPropagationContext: get a clone of the current thread's propagation context

/// Get a clone of the current thread's propagation context.
pub fn Fn() -> Option<PropagationContext> {
	Current.with(|ctx| ctx.borrow().clone())
}

use serde::{Deserialize, Serialize};

use crate::{
	Result,
	Tracing::{
		PropagationContext::PropagationContext::{
			Current,
			PropagationContextPropagationContext as PropagationContext,
		},
		TraceGenerator::TracingTraceGenerator as TraceGenerator,
	},
};
