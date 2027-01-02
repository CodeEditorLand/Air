//! # Security::TokenBucket::New: create a full bucket with `<capacity>` tokens and `<refill_rate>` per second

impl SecurityTokenBucket {
	/// Create a full bucket with `<capacity>` tokens and `<refill_rate>` per
	/// second.
	pub(crate) fn new(capacity: f64, refill_rate: f64) -> Self {
		Self::With_Clock(
			capacity,
			refill_rate,
			std::sync::Arc::new(Hosted::Time::System_Clock::New()),
		)
	}

	/// Create a full bucket over an injected monotonic clock.
	pub(crate) fn With_Clock(
		capacity: f64,

		refill_rate: f64,

		Clock: std::sync::Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		let Now = Clock.Uptime();

		Self {
			capacity,

			Clock,

			last_refill: Now,

			refill_rate,

			tokens: capacity,
		}
	}
}

use Hosted::Time::Clock as _;

use crate::Security::TokenBucket::SecurityTokenBucket;
