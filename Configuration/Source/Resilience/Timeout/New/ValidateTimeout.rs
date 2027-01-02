//! # LibraryAir::Resilience::Timeout::New::ValidateTimeout: return an error if `timeout` is zero or exceeds one hour

impl ResilienceTimeout {
	/// Return an error if `timeout` is zero or exceeds one hour.
	///
	/// # Errors
	///
	/// Returns a message when `timeout` is zero or its whole-second part is
	/// over 3600.
	pub fn ValidateTimeout(timeout: Duration) -> Result<(), String> {
		if timeout.is_zero() {
			return Err("Timeout must be greater than 0".to_string());
		}

		if timeout.as_secs() > 3600 {
			return Err("Timeout cannot exceed 1 hour".to_string());
		}

		Ok(())
	}
}

use std::time::{Duration, Instant};

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};
