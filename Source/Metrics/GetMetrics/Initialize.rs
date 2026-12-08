//! # Metrics::GetMetrics::Initialize: bring the collector up
//!
//! ## What this is
//!
//! Initialises the global collector and logs that it is ready.
//!
//! ## What it refuses
//!
//! - A silent start: the initialisation is logged, so a missing metrics line in
//!   the boot log means the call never ran.

use crate::{Result, dev_log};

pub fn Fn() -> Result<()> {
	let _collector = super::Fn();

	dev_log!("metrics", "[Metrics] Global metrics collector initialized");

	Ok(())
}
