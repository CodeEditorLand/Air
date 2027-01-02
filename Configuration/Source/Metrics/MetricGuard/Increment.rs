//! # Metrics::MetricGuard::Increment: add 1 while `current < max.saturating_sub(1)`; otherwise log an overflow warning and reset `current` to 0

impl MetricsMetricGuard {
	/// Add 1 while `current < max.saturating_sub(1)`; otherwise log an
	/// overflow warning and reset `current` to 0.
	///
	/// Always returns `true`.
	pub(crate) fn increment(&mut self) -> bool {
		if self.current < self.max.saturating_sub(1) {
			self.current += 1;

			true
		} else {
			dev_log!(
				"metrics",
				"warn: [Metrics] Metric overflow detected, wrapping around"
			);

			self.current = 0;

			true
		}
	}
}

use crate::{Metrics::MetricGuard::MetricsMetricGuard, dev_log};
