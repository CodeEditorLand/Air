//! # Tracing::PropagationContext::SetPropagationContext: set the propagation context for the current thread

/// Set the propagation context for the current thread.
pub fn Fn(context: PropagationContext) {
	Current.with(|ctx| {
		*ctx.borrow_mut() = Some(context);
	});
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
