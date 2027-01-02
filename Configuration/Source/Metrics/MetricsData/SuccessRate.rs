//! # Metrics::MetricsData::SuccessRate: `requests_successful / requests_total` as a percentage; `100.0` when `requests_total` is 0

impl MetricsMetricsData {
	/// `requests_successful / requests_total` as a percentage; `100.0` when
	/// `requests_total` is 0.
	pub fn SuccessRate(&self) -> f64 {
		if self.requests_total == 0 {
			return 100.0;
		}

		(self.requests_successful as f64 / self.requests_total as f64) * 100.0
	}
}

use serde::{Deserialize, Serialize};

use crate::Metrics::MetricsData::MetricsMetricsData;
