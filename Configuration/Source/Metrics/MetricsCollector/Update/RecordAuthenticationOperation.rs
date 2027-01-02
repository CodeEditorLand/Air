//! # Metrics::MetricsCollector::Update::RecordAuthenticationOperation: increment `authentication_operations`, and `authentication_failures` when `Success` is `false`

impl MetricsMetricsCollector {
	/// Increment `authentication_operations`, and `authentication_failures`
	/// when `Success` is `false`.
	pub fn RecordAuthenticationOperation(&self, Success: bool) {
		let _ = self.authentication_operations.fetch_add(1, Ordering::Relaxed);

		if !Success {
			let _ =
				self.authentication_failures.fetch_add(1, Ordering::Relaxed);
		}
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicI64, AtomicU64, Ordering},
};

use crate::{
	AirError,
	Metrics::{
		AggregationValidator::MetricsAggregationValidator as AggregationValidator,
		MetricsCollector::MetricsMetricsCollector,
		MinMaxUpdate::MinMaxUpdate,
	},
	Result,
	dev_log,
};
