use crate::Tracing::TraceGenerator::Struct;
use crate::dev_log;

impl Struct {
	/// Generate a new span ID
	pub fn GenerateSpanID() -> String {
		std::panic::catch_unwind(|| uuid::Uuid::new_v4().to_string())
			.unwrap_or_else(|e| {
				dev_log!(
					"air",
					"error: [Tracing] Panic in GenerateSpanID, using \
					 fallback: {:?}",
					e
				);

				format!("{:x}", rand::random::<u64>())
			})
	}
}
