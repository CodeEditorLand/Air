impl Struct {
	/// Generate a new trace ID with panic recovery
	pub fn GenerateTraceID() -> String {
		std::panic::catch_unwind(|| uuid::Uuid::new_v4().to_string())
			.unwrap_or_else(|e| {
				dev_log!(
					"air",
					"error: [Tracing] Panic in GenerateTraceID, using \
					 fallback: {:?}",
					e
				);

				format!("{:x}", rand::random::<u64>())
			})
	}
}

use crate::Tracing::TraceGenerator::Struct;
use crate::dev_log;
