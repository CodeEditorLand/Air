//! # Tracing::TraceGenerator::ImplDefault: `Default` for `TraceGenerator`

impl Default for TracingTraceGenerator {
	fn default() -> Self { Self::new() }
}

use crate::Tracing::TraceGenerator::TracingTraceGenerator;
