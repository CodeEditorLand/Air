//! # LibraryAir::Tracing::TraceGenerator::Methods::Identity::GenerateSpanID: generate a new span ID

impl TracingTraceGenerator {
	/// Generate a new span ID
	pub fn GenerateSpanID() -> String {
		std::panic::catch_unwind(Hosted::Identity::UUID::Mint).unwrap_or_else(
			|e| {
				dev_log!(
					"air",
					"error: [Tracing] Panic in GenerateSpanID, using \
					 fallback: {:?}",
					e
				);

				format!("{:x}", rand::random::<u64>())
			},
		)
	}
}

use crate::{Tracing::TraceGenerator::TracingTraceGenerator, dev_log};
