//! # Tracing::TraceGenerator::ImplDefault: `Default` for `TracingTraceGenerator`

impl Default for TracingTraceGenerator {
	fn default() -> Self { Self::new() }
}

use crate::Tracing::TraceGenerator::TracingTraceGenerator;
