//! # LibraryAir::Resilience::Timeout: cascading deadline management
//!
//! ## Contract
//!
//! - `new(<OperationTimeout>) -> Self`: sets the operation timeout with no
//!   global deadline.
//! - `WithDeadline(<GlobalDeadline>, <OperationTimeout>) -> Self`: sets both.
//! - `ValidateTimeout(<Timeout>) -> Result<(), String>` and
//!   `ValidateTimeoutResult(<Timeout>) -> Result<Duration, String>`: refuse a
//!   zero timeout or one over 3600 s (mechanism: `Result`).
//! - `RemainingTimeout() -> Duration`: the minimum of `operation_timeout` and
//!   the time left to the global deadline, or `operation_timeout` with no
//!   deadline.
//! - `EffectiveTimeout() -> Duration`: `RemainingTimeout` validated, falling
//!   back to 30 s on an invalid value or panic (mechanism: `catch_unwind`).
//! - `DeadlinePassed() -> bool`: `true` when the global deadline has passed,
//!   `false` with no deadline.
//! - `Remaining() -> Option<Duration>`, `EffectiveTimeout` and `IsExceeded()`
//!   are panic-safe wrappers: `Remaining` returns `None` on panic, `IsExceeded`
//!   returns `true` on panic.
//! - `GetGlobalDeadline() -> Option<Instant>` and `GetOperationTimeout() ->
//!   Duration`: return the stored fields.
//!
//! ## Limits
//!
//! - `ValidateTimeout` compares whole seconds (`as_secs`), so a value such as
//!   3600.5 s passes.
//! - The manager computes budgets only; it does not cancel or interrupt work.
//! - `catch_unwind` does not catch aborts (`panic = "abort"`).
//! - `Remaining()` returns `Some(0)` once the deadline has passed.

use std::time::{Duration, Instant};

use crate::dev_log;

/// Timeout manager with optional cascading global deadline.
pub struct TimeoutManager {

	/// Optional global deadline.
	global_deadline:Option<Instant>,

	/// Per-operation timeout.
	operation_timeout:Duration,
}

impl TimeoutManager {

	/// Create with an operation-scoped timeout and no global deadline.
	pub fn new(operation_timeout:Duration) -> Self {
		Self { global_deadline:None, operation_timeout }
	}

	/// Create with both a global deadline and an operation timeout.
	pub fn WithDeadline(
		global_deadline:Instant,

		operation_timeout:Duration,
	) -> Self {
		Self { global_deadline:Some(global_deadline), operation_timeout }
	}

	/// Return an error if `timeout` is zero or exceeds one hour.
	///
	/// # Errors
	///
	/// Returns a message when `timeout` is zero or its whole-second part is
	/// over 3600.
	pub fn ValidateTimeout(timeout:Duration) -> Result<(), String> {
		if timeout.is_zero() {
			return Err("Timeout must be greater than 0".to_string());
		}

		if timeout.as_secs() > 3600 {
			return Err("Timeout cannot exceed 1 hour".to_string());
		}

		Ok(())
	}

	/// Return `Ok(timeout)` or an error string; used by fallback paths.
	///
	/// # Errors
	///
	/// Returns the same errors as `ValidateTimeout`.
	pub fn ValidateTimeoutResult(timeout:Duration) -> Result<Duration, String> {
		if timeout.is_zero() {
			return Err("Timeout must be greater than 0".to_string());
		}

		if timeout.as_secs() > 3600 {
			return Err("Timeout cannot exceed 1 hour".to_string());
		}

		Ok(timeout)
	}

	/// Time remaining until the global deadline, or `None` if none is set;
	/// returns `Some(0)` once the deadline has passed.
	pub fn remaining(&self) -> Option<Duration> {
		self.global_deadline.map(|deadline| {
			deadline
				.checked_duration_since(Instant::now())
				.unwrap_or(Duration::from_secs(0))
		})
	}

	/// Panic-safe `remaining()`. Returns `None` on panic (fail-open).
	pub fn Remaining(&self) -> Option<Duration> {
		std::panic::catch_unwind(|| self.remaining()).unwrap_or_else(|e| {
			dev_log!(
				"resilience",

				"error: [TimeoutManager] Panic in Remaining: {:?}",

				e
			);

			None
		})
	}

	/// Minimum of `operation_timeout` and remaining deadline time.
	pub fn RemainingTimeout(&self) -> Duration {
		match self.remaining() {
			Some(remaining) => self.operation_timeout.min(remaining),

			None => self.operation_timeout,
		}
	}

	/// Panic-safe `RemainingTimeout()`. Falls back to 30 s on invalid/panic.
	pub fn EffectiveTimeout(&self) -> Duration {
		std::panic::catch_unwind(|| {
			let timeout = self.RemainingTimeout();

			A!(Take_Ok_Or(
				Self::ValidateTimeoutResult(timeout),

				valid_timeout,

				_,

				Duration::from_secs(30)
			))
		})
		.unwrap_or_else(|e| {
			dev_log!(
				"resilience",

				"error: [TimeoutManager] Panic in EffectiveTimeout: {:?}",

				e
			);

			Duration::from_secs(30)
		})
	}

	/// `true` when the global deadline has passed.
	pub fn DeadlinePassed(&self) -> bool {
		self.global_deadline
			.map_or(false, |deadline| Instant::now() >= deadline)
	}

	/// Panic-safe `DeadlinePassed()`. Returns `true` on panic (fail-safe).
	pub fn IsExceeded(&self) -> bool {
		std::panic::catch_unwind(|| self.DeadlinePassed()).unwrap_or_else(|e| {
			dev_log!(
				"resilience",

				"error: [TimeoutManager] Panic in IsExceeded: {:?}",

				e
			);

			true
		})
	}

	/// Return the global deadline, or `None` when none is set.
	pub fn GetGlobalDeadline(&self) -> Option<Instant> { self.global_deadline }

	/// Return the operation timeout.
	pub fn GetOperationTimeout(&self) -> Duration { self.operation_timeout }
}
