//! # Metrics::MetricsCollector::Record::RecordUpdateCheck: increment `updates_checked`, and `updates_applied` when `UpdatesAvailable` is `true`

impl MetricsMetricsCollector {
	/// Increment `updates_checked`, and `updates_applied` when
	/// `UpdatesAvailable` is `true`.
	pub fn RecordUpdateCheck(&self, UpdatesAvailable: bool) {
		let _ = self.updates_checked.fetch_add(1, Ordering::Relaxed);

		if UpdatesAvailable {
			let _ = self.updates_applied.fetch_add(1, Ordering::Relaxed);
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
