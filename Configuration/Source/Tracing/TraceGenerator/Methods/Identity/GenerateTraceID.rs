//! # LibraryAir::Tracing::TraceGenerator::Methods::Identity::GenerateTraceID: generate a new trace ID with panic recovery

impl TracingTraceGenerator {
	/// Generate a new trace ID with panic recovery
	pub fn GenerateTraceID() -> String {
		std::panic::catch_unwind(Hosted::Identity::UUID::Mint).unwrap_or_else(
			|e| {
				dev_log!(
					"air",
					"error: [Tracing] Panic in GenerateTraceID, using \
					 fallback: {:?}",
					e
				);

				format!("{:x}", rand::random::<u64>())
			},
		)
	}
}

use crate::{Tracing::TraceGenerator::TracingTraceGenerator, dev_log};
