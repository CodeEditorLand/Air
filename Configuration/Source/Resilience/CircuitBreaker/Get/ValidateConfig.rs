impl Struct {
	/// Validate that `FailureThreshold`, `SuccessThreshold` and `TimeoutSecs`
	/// are all greater than zero.
	///
	/// # Errors
	///
	/// Returns a message naming the first zero field.
	pub fn ValidateConfig(config:&CircuitBreakerConfig) -> Result<(), String> {
		if config.FailureThreshold == 0 {
			return Err("FailureThreshold must be greater than 0".to_string());
		}

		if config.SuccessThreshold == 0 {
			return Err("SuccessThreshold must be greater than 0".to_string());
		}

		if config.TimeoutSecs == 0 {
			return Err("TimeoutSecs must be greater than 0".to_string());
		}

		Ok(())
	}
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::{Duration, Instant},
};
use tokio::sync::{RwLock, broadcast};
use crate::dev_log;
use crate::Resilience::CircuitBreakerConfig::Struct as CircuitBreakerConfig;
use crate::Resilience::CircuitEvent::Struct as CircuitEvent;
use crate::Resilience::CircuitState::Enum as CircuitState;
use crate::Resilience::CircuitStatistics::Struct as CircuitStatistics;
use crate::Resilience::CircuitBreaker::Struct;
