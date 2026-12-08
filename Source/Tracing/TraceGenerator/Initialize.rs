//! # TraceGenerator::Initialize: install the generator
//!
//! ## What this is
//!
//! Builds the global generator - default or with the caller's sampling config -
//! and installs it, logging that tracing is live.
//!
//! ## What it refuses
//!
//! - A silent start: the initialisation is logged, so a missing `[Tracing]` line
//!   means the call never ran.
//! - A half-built generator: a sampling error returns before anything is
//!   installed.

use super::{Instance, SamplingConfig, TraceGenerator};

pub fn Fn(sampling_config:Option<SamplingConfig>) -> crate::Result<()> {
	let generator = match sampling_config {
		Some(config) => TraceGenerator::with_sampling(config)?,

		None => TraceGenerator::new(),
	};

	let _old = Instance::Const.set(generator);

	crate::dev_log!(
		"air",
		"[Tracing] Trace generator initialized with tracing"
	);

	Ok(())
}
