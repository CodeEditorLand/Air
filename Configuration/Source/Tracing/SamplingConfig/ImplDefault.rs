//! # Tracing::SamplingConfig::ImplDefault: `Default` for `SamplingConfiguration`

impl Default for SamplingConfiguration {
	fn default() -> Self {
		Self {
			critical_sample_rate: 1.0,

			max_spans_per_trace: 1000,

			sample_rate: 0.1,

			trace_ttl_ms: 3600000,
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::{AirError, Result, Tracing::SamplingConfig::SamplingConfiguration};
