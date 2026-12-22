//! # Tracing::SamplingConfig: how much tracing to keep
//!
//! ## Contract
//!
//! - `SamplingConfig`: serializable sampling policy holding `sample_rate`,
//!   `critical_sample_rate`, `max_spans_per_trace` and `trace_ttl_ms`.
//! - `Default`: `sample_rate = 0.1`, `critical_sample_rate = 1.0`,
//!   `max_spans_per_trace = 1000`, `trace_ttl_ms = 3600000` (one hour).
//! - `validate(&self) -> Result<()>`: returns `Ok(())` only when both rates lie
//!   in `0.0..=1.0` and both limits are non-zero.
//! - Refuses a `sample_rate` or `critical_sample_rate` outside `0.0..=1.0` when
//!   `validate` runs (mechanism: `Result` with `AirError::Internal`).
//! - Refuses `max_spans_per_trace == 0` or `trace_ttl_ms == 0` when `validate`
//!   runs (mechanism: `Result` with `AirError::Internal`).
//!
//! ## Limits
//!
//! - Validation is not enforced by the type: the fields are public, so a caller
//!   can install an unvalidated configuration directly.
//! - `NaN` rates pass the comparison checks because both `< 0.0` and `> 1.0`
//!   are false for `NaN`.
//! - `validate` does not bound `trace_ttl_ms` above or check cross-field
//!   consistency.

use serde::{Deserialize, Serialize};

use crate::{AirError, Result};

/// Sampling configuration for trace generation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplingConfig {

	/// Sample rate (0.0 to 1.0) - fraction of traces to collect.
	pub sample_rate:f64,

	/// Sample rate for critical operations (0.0 to 1.0).
	pub critical_sample_rate:f64,

	/// Max spans per trace to prevent memory bloat.
	pub max_spans_per_trace:usize,

	/// Trace TTL in milliseconds before cleanup.
	pub trace_ttl_ms:u64,
}

impl Default for SamplingConfig {

	fn default() -> Self {
		Self {
			critical_sample_rate:1.0,

			max_spans_per_trace:1000,

			sample_rate:0.1,

			trace_ttl_ms:3600000,
		}
	}
}

impl SamplingConfig {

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
