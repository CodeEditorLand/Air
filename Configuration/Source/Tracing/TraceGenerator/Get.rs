//! # TraceGenerator::Get: fetch or create the generator
//!
//! ## What this is
//!
//! Returns the global generator, creating a default one on first use.
//!
//! ## What it refuses
//!
//! - A missing generator: a caller never sees `None`, because the default is
//!   created on demand.

use super::{Instance, TraceGenerator};

pub fn Fn() -> &'static TraceGenerator {
	Instance::Const.get_or_init(TraceGenerator::new)
}
