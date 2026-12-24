use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;

/// Drop every bucket whose last refill is older than `interval`.
pub fn Fn(
	Buckets:&BBTreeMap<String, TokenBucket>,

	Now:std::time::Instant,

	Interval:Duration,
) {
	let mut Stale:Vec<String> = Vec::new();

	let _ = Buckets.scan::<String, ()>(.., |Key, Bucket| {
		if Now.duration_since(Bucket.last_refill) >= Interval {
			Stale.push(Key.clone());
		}

		std::ops::ControlFlow::Continue(())
	});

	for Key in Stale {
		Buckets.remove(&Key);
	}
}
