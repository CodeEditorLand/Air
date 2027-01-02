//! # LibraryAir::Resilience::Timeout::New::ValidateTimeoutResult: return `Ok(timeout)` or an error string; used by fallback paths

impl ResilienceTimeout {
	/// Return `Ok(timeout)` or an error string; used by fallback paths.
	///
	/// # Errors
	///
	/// Returns the same errors as `ValidateTimeout`.
	pub fn ValidateTimeoutResult(
		timeout: Duration,
	) -> Result<Duration, String> {
		if timeout.is_zero() {
			return Err("Timeout must be greater than 0".to_string());
		}

		if timeout.as_secs() > 3600 {
			return Err("Timeout cannot exceed 1 hour".to_string());
		}

		Ok(timeout)
	}
}

use std::time::{Duration, Instant};

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};
