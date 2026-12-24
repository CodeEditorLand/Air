impl Struct {
	/// Create a new trace generator with custom sampling.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<sampling_config>` fails
	/// `validate`.
	pub fn WithSampling(sampling_config:SamplingConfig) -> Result<Self> {
		sampling_config.validate().map_err(|e| {
			AirError::Internal(format!("Invalid sampling config: {}", e))
		})?;

		Ok(Self {
			sampling_config:Arc::new(RwLock::new(sampling_config)),
			trace_spans:Arc::new(BBTreeMap::new()),
		})
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use tokio::sync::RwLock;

use crate::AirError;
use crate::Result;
use crate::Tracing::SamplingConfig::Struct as SamplingConfig;
use crate::Tracing::TraceGenerator::Struct;
use crate::Tracing::TraceSpan::Struct as TraceSpan;
