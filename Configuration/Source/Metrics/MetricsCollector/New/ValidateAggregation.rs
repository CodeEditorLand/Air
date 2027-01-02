//! # Metrics::MetricsCollector::New::ValidateAggregation: lock the aggregator and run its validator, mapping its error to `AirError::Internal`; a poisoned lock is logged and returns `Ok(())`

impl MetricsMetricsCollector {
	/// Lock the aggregator and run its validator, mapping its error to
	/// `AirError::Internal`; a poisoned lock is logged and returns `Ok(())`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the validator returns `Err`; the
	/// current validator never does.
	pub fn ValidateAggregation(&self) -> Result<()> {
		match self.aggregator.lock() {
			Ok(mut validator) => {
				validator.validate().map_err(|e| AirError::Internal(e))
			},

			Err(_) => {
				dev_log!(
					"metrics",
					"warn: [Metrics] Failed to acquire aggregation validator \
					 lock"
				);

				Ok(())
			},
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
