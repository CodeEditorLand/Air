impl Struct {
	/// Validate that `max_concurrent`, `max_queue` and `timeout_secs` are all
	/// greater than zero.
	///
	/// # Errors
	///
	/// Returns a message naming the first zero field.
	pub fn ValidateConfig(config:&BulkheadConfig) -> Result<(), String> {
		if config.max_concurrent == 0 {
			return Err("max_concurrent must be greater than 0".to_string());
		}

		if config.max_queue == 0 {
			return Err("max_queue must be greater than 0".to_string());
		}

		if config.timeout_secs == 0 {
			return Err("timeout_secs must be greater than 0".to_string());
		}

		Ok(())
	}
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, AtomicU64, Ordering},
	},
	time::Duration,
};
use crate::dev_log;
use crate::Resilience::BulkheadConfig::Struct as BulkheadConfig;
use crate::Resilience::BulkheadStatistics::Struct as BulkheadStatistics;
use crate::Resilience::BulkheadExecutor::Struct;
