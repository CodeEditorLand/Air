//! # Metrics::MetricsData::ErrorRate: `errors_total / requests_total` as a percentage; `0.0` when `requests_total` is 0

impl MetricsMetricsData {
	/// `errors_total / requests_total` as a percentage; `0.0` when
	/// `requests_total` is 0.
	pub fn ErrorRate(&self) -> f64 {
		if self.requests_total == 0 {
			return 0.0;
		}

		(self.errors_total as f64 / self.requests_total as f64) * 100.0
	}
}

use serde::{Deserialize, Serialize};

use crate::Metrics::MetricsData::MetricsMetricsData;
