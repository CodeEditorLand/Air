//! # Tracing::SamplingConfig::Validate: validate rates and limits

impl SamplingConfiguration {
	/// Validate rates and limits.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when a rate is outside `0.0..=1.0` or
	/// either limit is zero.
	pub fn validate(&self) -> Result<()> {
		if self.sample_rate < 0.0 || self.sample_rate > 1.0 {
			return Err(AirError::Internal(
				"sample_rate must be between 0.0 and 1.0".to_string(),
			));
		}

		if self.critical_sample_rate < 0.0 || self.critical_sample_rate > 1.0 {
			return Err(AirError::Internal(
				"critical_sample_rate must be between 0.0 and 1.0".to_string(),
			));
		}

		if self.max_spans_per_trace == 0 {
			return Err(AirError::Internal(
				"max_spans_per_trace must be greater than 0".to_string(),
			));
		}

		if self.trace_ttl_ms == 0 {
			return Err(AirError::Internal(
				"trace_ttl_ms must be greater than 0".to_string(),
			));
		}

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use crate::{AirError, Result, Tracing::SamplingConfig::SamplingConfiguration};
