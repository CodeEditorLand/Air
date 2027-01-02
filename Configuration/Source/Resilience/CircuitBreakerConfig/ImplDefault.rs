//! # LibraryAir::Resilience::CircuitBreakerConfig::ImplDefault: return the default thresholds: 5 failures, 2 successes, 60 s timeout

impl Default for CircuitBreakerConfiguration {
	/// Return the default thresholds: 5 failures, 2 successes, 60 s timeout.
	fn default() -> Self {
		Self { FailureThreshold: 5, SuccessThreshold: 2, TimeoutSecs: 60 }
	}
}

use serde::{Deserialize, Serialize};

use crate::Resilience::CircuitBreakerConfig::CircuitBreakerConfiguration;
