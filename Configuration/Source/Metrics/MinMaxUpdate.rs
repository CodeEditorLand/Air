//! # Metrics::MinMaxUpdate: update a min/max pair
//!
//! ## Contract
//!
//! - `MinMaxUpdate(<Min>, <Max>, <Value>)`: lowers `Min` when `<Value>` is
//!   below it and raises `Max` when `<Value>` is above it, in the same call;
//!   each extreme is left unchanged when `<Value>` is on the other side.
//! - `MUST` write each extreme with a `compare_exchange_weak` retry loop
//!   (mechanism: `match` on the exchange result).
//!
//! ## Limits
//!
//! - A value equal to the current `Min` or `Max` leaves that extreme unchanged.
//! - `Relaxed` ordering is used on every load and exchange; no ordering is
//!   provided to other threads.
//! - A reader loading `Min` and `Max` separately can observe values from
//!   different instants.

/// Lower `MinMetric` to `Value` when it is below, and raise `MaxMetric` to
/// `Value` when it is above, using independent `Relaxed` CAS retry loops.
pub(crate) fn MinMaxUpdate(
	MinMetric:&AtomicU64,

	MaxMetric:&AtomicU64,

	Value:u64,
) {

	let mut CurrentMin = MinMetric.load(Ordering::Relaxed);

	while Value < CurrentMin {
		match MinMetric.compare_exchange_weak(
			CurrentMin,

			Value,

			Ordering::Relaxed,

			Ordering::Relaxed,
		) {
			Ok(_) => break,

			Err(NewMin) => CurrentMin = NewMin,
		}
	}

	let mut CurrentMax = MaxMetric.load(Ordering::Relaxed);

	while Value > CurrentMax {
		match MaxMetric.compare_exchange_weak(
			CurrentMax,

			Value,

			Ordering::Relaxed,

			Ordering::Relaxed,
		) {
			Ok(_) => break,

			Err(NewMax) => CurrentMax = NewMax,
		}
	}
}

use std::sync::atomic::{AtomicU64, Ordering};
