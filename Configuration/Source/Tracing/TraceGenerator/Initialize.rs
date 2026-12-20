//! # TraceGenerator::Initialize: install the generator
//!
//! ## Contract
//!
//! - `Fn(sampling_config) -> crate::Result<()>`: builds the global generator,
//!   default or validated with the caller's sampling config, installs it in
//!   `Instance::Const` and logs that tracing is live.
//! - Refuses an invalid sampling config when `WithSampling` fails (mechanism:
//!   `Result` with `?` before the store is written).
//! - `MUST` install only the first generator written to the `OnceLock`.
//!
//! ## Limits
//!
//! - A second call does not replace the installed generator and does not report
//!   the failure: `OnceLock::set` returns the rejected value, which is
//!   discarded, and the success log still runs.
//! - Does not check whether tracing was already initialised.

use super::{Instance, SamplingConfig, TraceGenerator};

/// Build and install the global trace generator, using `<sampling_config>`
/// when supplied and default sampling otherwise.
///
/// # Errors
///
/// Returns the error from `TraceGenerator::WithSampling` when
/// `<sampling_config>` fails validation; nothing is installed in that case.
pub fn Fn(sampling_config:Option<SamplingConfig>) -> crate::Result<()> {

	let generator = match sampling_config {
		Some(config) => TraceGenerator::WithSampling(config)?,

		None => TraceGenerator::new(),
	};

	let _old = Instance::Const.set(generator);

	crate::dev_log!(
		"air",

		"[Tracing] Trace generator initialized with tracing"
	);

	Ok(())
}
