//! # TraceGenerator::Get: fetch or create the generator
//!
//! ## Contract
//!
//! - `Fn() -> &'static TraceGenerator`: returns the global generator,
//!   initialising it with default sampling on first call (mechanism:
//!   `OnceLock::get_or_init`).
//!
//! ## Limits
//!
//! - Never returns `None` and never reports an error; if initialisation already
//!   happened through `Initialize::Fn`, that instance is returned unchanged.
//! - Does not accept a custom sampling configuration; use `Initialize::Fn`.

/// Return the process-wide trace generator, creating a default one on first
/// call.
pub fn Fn() -> &'static TraceGenerator {
	Instance::Const.get_or_init(TraceGenerator::new)
}

use crate::Tracing::TraceGenerator::Instance;
use crate::Tracing::TraceGenerator::Struct as TraceGenerator;
