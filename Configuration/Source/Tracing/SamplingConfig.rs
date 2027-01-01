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

#[path = "SamplingConfig/ImplDefault.rs"]
pub mod ImplDefault;

#[path = "SamplingConfig/Validate.rs"]
pub mod Validate;

/// Sampling configuration for trace generation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplingConfiguration {
	/// Sample rate (0.0 to 1.0) - fraction of traces to collect.
	pub sample_rate: f64,

	/// Sample rate for critical operations (0.0 to 1.0).
	pub critical_sample_rate: f64,

	/// Max spans per trace to prevent memory bloat.
	pub max_spans_per_trace: usize,

	/// Trace TTL in milliseconds before cleanup.
	pub trace_ttl_ms: u64,
}

use serde::{Deserialize, Serialize};

use crate::{AirError, Result};
