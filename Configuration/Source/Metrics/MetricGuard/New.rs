//! # Metrics::MetricGuard::New: create a guard with `current` and ceiling `max`

impl MetricsMetricGuard {
	/// Create a guard with `current` and ceiling `max`.
	pub(crate) fn new(current: u64, max: u64) -> Self { Self { current, max } }
}

use crate::{Metrics::MetricGuard::MetricsMetricGuard, dev_log};
