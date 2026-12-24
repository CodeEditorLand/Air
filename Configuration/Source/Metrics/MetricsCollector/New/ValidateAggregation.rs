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
