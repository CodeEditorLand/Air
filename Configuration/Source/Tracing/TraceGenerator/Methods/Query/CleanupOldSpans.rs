//! # LibraryAir::Tracing::TraceGenerator::Methods::Query::CleanupOldSpans: remove completed spans whose end time is at least `<older_than_ms>` old, defaulting to `trace_ttl_ms`, and return the count removed

impl TracingTraceGenerator {
	/// Remove completed spans whose end time is at least `<older_than_ms>`
	/// old, defaulting to `trace_ttl_ms`, and return the count removed.
	pub async fn CleanupOldSpans(
		&self,

		older_than_ms: Option<u64>,
	) -> Result<usize> {
		let Now = crate::Utility::CurrentTimestamp();

		let ttl = match older_than_ms {
			Some(Value) => Value,

			None => self.sampling_config.read().await.trace_ttl_ms,
		};

		let mut Stale = Vec::new();

		let _ = self.trace_spans.scan::<String, ()>(.., |Key, span| {
			if span.end_time.is_some_and(|end| Now.saturating_sub(end) >= ttl) {
				Stale.push(Key.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let mut Removed = 0usize;

		for Key in Stale {
			if self.trace_spans.remove(&Key).is_some() {
				Removed += 1;
			}
		}

		Ok(Removed)
	}
}

use crate::{AirError, Result, Tracing::TraceGenerator::TracingTraceGenerator};
