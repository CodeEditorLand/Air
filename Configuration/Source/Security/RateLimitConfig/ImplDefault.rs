//! # LibraryAir::Security::RateLimitConfig::ImplDefault: return the default thresholds: 100/s per IP, 50/s per client, burst 200, refill interval 100 ms

impl Default for RateLimitConfiguration {
	/// Return the default thresholds: 100/s per IP, 50/s per client, burst 200,
	/// refill interval 100 ms.
	fn default() -> Self {
		Self {
			burst_capacity: 200,

			refill_interval_ms: 100,

			requests_per_second_client: 50,

			requests_per_second_ip: 100,
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::Security::RateLimitConfig::RateLimitConfiguration;
