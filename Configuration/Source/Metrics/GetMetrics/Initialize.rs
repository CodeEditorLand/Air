//! # Metrics::GetMetrics::Initialize: bring the collector up
//!
//! ## Contract
//!
//! - `Fn() -> Result<()>`: touches `GetMetrics::Fn` so the collector exists,
//!   then logs `[Metrics] Global metrics collector initialized` on tag
//!   `metrics`; always returns `Ok(())`.
//!
//! ## Limits
//!
//! - Never returns `Err`, although its signature is `Result`.
//! - Emits a log line only; nothing else is initialised or checked.

/// Force the process-wide collector into existence and log that it is ready.
///
/// Always returns `Ok(())`.
pub fn Fn() -> Result<()> {
	let _collector = super::Fn();

	dev_log!("metrics", "[Metrics] Global metrics collector initialized");

	Ok(())
}

use crate::Result;
use crate::dev_log;
