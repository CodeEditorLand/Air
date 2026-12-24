impl Struct {
	/// Create a new trace generator with default sampling.
	pub fn new() -> Self {
		Self {
			sampling_config:Arc::new(RwLock::new(SamplingConfig::default())),

			trace_spans:Arc::new(BBTreeMap::new()),
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use tokio::sync::RwLock;

use crate::Tracing::SamplingConfig::Struct as SamplingConfig;
use crate::Tracing::TraceGenerator::Struct;
use crate::Tracing::TraceSpan::Struct as TraceSpan;
