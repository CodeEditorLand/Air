//! # LibraryAir::Tracing::TraceGenerator::Methods::Construction::New: create a new trace generator with default sampling

impl TracingTraceGenerator {
	/// Create a new trace generator with default sampling.
	pub fn new() -> Self {
		Self {
			sampling_config: Arc::new(RwLock::new(SamplingConfig::default())),

			trace_spans: Arc::new(BBTreeMap::new()),
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use tokio::sync::RwLock;

use crate::Tracing::{
	SamplingConfig::SamplingConfiguration as SamplingConfig,
	TraceGenerator::TracingTraceGenerator,
	TraceSpan::TracingTraceSpan as TraceSpan,
};
