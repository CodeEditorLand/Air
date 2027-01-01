//! # LibraryAir::Resilience::CircuitBreaker: fault isolation
//!
//! ## Contract
//!
//! - `new(<Name>, <Config>) -> Self`: creates a `Closed` breaker with zeroed
//!   counters and a broadcast channel (capacity 1000) for `CircuitEvent`.
//! - `With_Clock(<Name>, <Config>, <Clock>) -> Self`: the same breaker over an
//!   injected `Hosted::Time::Clock`; the last-failure recovery timeout is
//!   measured in monotonic uptime from that clock.
//! - `GetEventTransmitter() -> broadcast::Sender<CircuitEvent>`: clones the
//!   event sender.
//! - `GetState() -> CircuitState`: current state.
//! - `ValidateState() -> Result<(), String>`: refuses `Closed` with non-zero
//!   successes and `HalfOpen` with successes at or above `SuccessThreshold`
//!   (mechanism: `Result`); inconsistent `Closed`/`Open` failure counts only
//!   log a warning.
//! - `RecordSuccess()`: resets failures in `Closed`; in `HalfOpen` counts a
//!   success and transitions to `Closed` at `SuccessThreshold`.
//! - `RecordFailure()`: records the failure time; in `Closed` counts failures
//!   and transitions to `Open` at `FailureThreshold`; in `HalfOpen` transitions
//!   to `Open`.
//! - `AttemptRecovery() -> bool`: in `Open`, transitions to `HalfOpen` when
//!   `TimeoutSecs` elapsed since the last failure (injected clock uptime) and
//!   returns `true`; returns whether the state is `HalfOpen` otherwise.
//! - `GetStatistics() -> CircuitStatistics`: snapshot of state and counters.
//! - `ValidateConfig(&CircuitBreakerConfig) -> Result<(), String>`: refuses
//!   zero thresholds or timeout (mechanism: `Result`).
//! - `MUST` publish a `CircuitEvent` before every state change; transitions
//!   other than `Closed -> Open`, `HalfOpen -> Open`, `Open -> HalfOpen` and
//!   `HalfOpen -> Closed` are refused (mechanism: `match`).
//!
//! ## Limits
//!
//! - No call admission: the breaker neither executes nor rejects requests; the
//!   caller must check `GetState`/`AttemptRecovery`.
//! - `RecordSuccess`, `RecordFailure` and `AttemptRecovery` discard transition
//!   errors with `let _ =`.
//! - `ValidateState` warnings for failure-count mismatches are logged, not
//!   returned.
//! - Transition events are sent with `let _ = EventTx.send`, so a full channel
//!   or missing subscriber does not fail the transition.

#[path = "CircuitBreaker/New.rs"]
pub mod New;

#[path = "CircuitBreaker/Transition.rs"]
pub mod Transition;

#[path = "CircuitBreaker/Get.rs"]
pub mod Get;

/// Circuit breaker for fault isolation with state consistency validation and
/// event publishing.
pub struct ResilienceCircuitBreaker {
	/// Breaker name used in events and errors.
	Name: String,

	/// Current state behind an async read/write lock. Transitions are a
	/// check-then-publish-then-write sequence over a three-variant enum, not
	/// a scalar swap, so the lock stays.
	State: Arc<RwLock<CircuitState>>,

	/// Configured thresholds and recovery timeout.
	Config: CircuitBreakerConfig,

	/// Failure count since the last reset.
	FailureCount: Arc<AtomicU32>,

	/// Success count in the current `HalfOpen` probe.
	SuccessCount: Arc<AtomicU32>,

	/// Monotonic uptime of the most recent failure. `Option<Duration>` has no
	/// atomic representation, so it stays behind a lock.
	LastFailureTime: Arc<RwLock<Option<Duration>>>,

	/// Broadcast sender for state transition events.
	EventTx: Arc<broadcast::Sender<CircuitEvent>>,

	/// Number of completed state transitions.
	StateTransitionCounter: Arc<AtomicU32>,

	/// Injected monotonic clock for the recovery timeout.
	Clock: Arc<dyn Hosted::Time::Clock>,
}

impl std::fmt::Debug for ResilienceCircuitBreaker {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("Name", &self.Name)
			.field("Config", &self.Config)
			.field("LastFailureTime", &self.LastFailureTime)
			.finish()
	}
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::Duration,
};

use tokio::sync::{RwLock, broadcast};

use crate::{
	Resilience::{
		CircuitBreakerConfig::CircuitBreakerConfiguration as CircuitBreakerConfig,
		CircuitEvent::ResilienceCircuitEvent as CircuitEvent,
		CircuitState::ResilienceCircuitState as CircuitState,
		CircuitStatistics::ResilienceCircuitStatistics as CircuitStatistics,
	},
	dev_log,
};
