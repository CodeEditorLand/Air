use std::sync::{
	Arc,
	atomic::{AtomicI64, AtomicU64, Ordering},
};
use crate::AirError;
use crate::Metrics::AggregationValidator::Struct as AggregationValidator;
use crate::Metrics::MinMaxUpdate::MinMaxUpdate;
use crate::Result;
use crate::dev_log;
use crate::Metrics::MetricsCollector::Struct;

impl Struct {
	/// Increment `authentication_operations`, and `authentication_failures`
	/// when `Success` is `false`.
	pub fn RecordAuthenticationOperation(&self, Success:bool) {
		let _ = self.authentication_operations.fetch_add(1, Ordering::Relaxed);

		if !Success {
			let _ =
				self.authentication_failures.fetch_add(1, Ordering::Relaxed);
		}
	}
}
