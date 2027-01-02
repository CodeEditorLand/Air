//! # LibraryAir::Tracing::TraceGenerator::Methods::Sampling::ShouldSample: determine if a trace should be sampled based on configuration

impl TracingTraceGenerator {
	/// Determine if a trace should be sampled based on configuration.
	pub async fn ShouldSample(&self, is_critical: bool) -> bool {
		let config = self.sampling_config.read().await;

		let rate = if is_critical {
			config.critical_sample_rate
		} else {
			config.sample_rate
		};

		rand::random::<f64>() < rate
	}
}

use crate::Tracing::TraceGenerator::TracingTraceGenerator;
