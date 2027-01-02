//! # LibraryAir::Security::RateLimiter::PruneStale: drop every bucket whose last refill is older than `interval` according to the `Now` monotonic uptime reading from the injected clock

/// Drop every bucket whose last refill is older than `interval` according to
/// the `Now` monotonic uptime reading from the injected clock.
pub(crate) fn Fn(
	Buckets: &BBTreeMap<String, TokenBucket>,

	Now: Duration,

	Interval: Duration,
) {
	let mut Stale: Vec<String> = Vec::new();

	let _ = Buckets.scan::<String, ()>(.., |Key, Bucket| {
		if Now.saturating_sub(Bucket.last_refill) >= Interval {
			Stale.push(Key.clone());
		}

		std::ops::ControlFlow::Continue(())
	});

	for Key in Stale {
		// Re-check under the entry's latch: a concurrent request may have
		// refilled the bucket after the scan saw it as stale.
		Buckets.remove_if(&Key, |_, Existing| {
			Now.saturating_sub(Existing.last_refill) >= Interval
		});
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::{
	Result,
	Security::{
		RateLimitConfig::RateLimitConfiguration as RateLimitConfig,
		RateLimitStatus::SecurityRateLimitStatus as RateLimitStatus,
		TokenBucket::SecurityTokenBucket as TokenBucket,
	},
};
