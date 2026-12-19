//! # Metrics::MinMaxUpdate: update a min/max pair
//!
//! ## Contract
//!
//! - `MinMaxUpdate(<Min>, <Max>, <Value>)`: lowers `Min` when `<Value>` is
//!   below it, else raises `Max` when `<Value>` is above it, else leaves both
//!   unchanged.
//! - `MUST` write each extreme with a `compare_exchange_weak` retry loop
//!   (mechanism: `match` on the exchange result).
//!
//! ## Limits
//!
//! - Only one extreme is updated per call: a value below `Min` never raises
//!   `Max`, and a value above `Max` never lowers `Min` (`else if`).
//! - A value equal to the current `Min` or `Max` is ignored.
//! - `Relaxed` ordering is used on every load and exchange; no ordering is
//!   provided to other threads.
//! - A reader loading `Min` and `Max` separately can observe values from
//!   different instants.

use std::sync::atomic::{AtomicU64, Ordering};

/// Lower `MinMetric` or raise `MaxMetric` to `Value` with `Relaxed` CAS
/// retry loops; leaves both unchanged when `Value` is inside the range.
pub(crate) fn MinMaxUpdate(
	MinMetric:&AtomicU64,

	MaxMetric:&AtomicU64,

	Value:u64,
) {
	let mut CurrentMin = MinMetric.load(Ordering::Relaxed);

	let mut CurrentMax = MaxMetric.load(Ordering::Relaxed);

	loop {
		if Value < CurrentMin {
			match MinMetric.compare_exchange_weak(
				CurrentMin,
				Value,
				Ordering::Relaxed,
				Ordering::Relaxed,
			) {
				Ok(_) => break,

				Err(NewMin) => CurrentMin = NewMin,
			}
		} else if Value > CurrentMax {
			match MaxMetric.compare_exchange_weak(
				CurrentMax,
				Value,
				Ordering::Relaxed,
				Ordering::Relaxed,
			) {
				Ok(_) => break,

				Err(NewMax) => CurrentMax = NewMax,
			}
		} else {
			break;
		}
	}
}
