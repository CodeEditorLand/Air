//! # Metrics::MetricsData::DownloadSuccessRate: `downloads_completed / downloads_total` as a percentage; `100.0` when `downloads_total` is 0

impl MetricsMetricsData {
	/// `downloads_completed / downloads_total` as a percentage; `100.0` when
	/// `downloads_total` is 0.
	pub fn DownloadSuccessRate(&self) -> f64 {
		if self.downloads_total == 0 {
			return 100.0;
		}

		(self.downloads_completed as f64 / self.downloads_total as f64) * 100.0
	}
}

use serde::{Deserialize, Serialize};

use crate::Metrics::MetricsData::MetricsMetricsData;
