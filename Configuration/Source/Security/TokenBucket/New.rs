impl Struct {

	/// Create a full bucket with `<capacity>` tokens and `<refill_rate>` per
	/// second.
	pub(crate) fn new(capacity:f64, refill_rate:f64) -> Self {
		Self {
			capacity,

			last_refill:std::time::Instant::now(),

			refill_rate,

			tokens:capacity,
		}
	}
}

use crate::Security::TokenBucket::Struct;
