/// Set the propagation context for the current thread.
pub fn Fn(context:PropagationContext) {
	Current.with(|ctx| {
		*ctx.borrow_mut() = Some(context);
	});
}

use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Tracing::TraceGenerator::Struct as TraceGenerator;
use crate::Tracing::PropagationContext::PropagationContext::Struct as PropagationContext;
use crate::Tracing::PropagationContext::PropagationContext::Current;
