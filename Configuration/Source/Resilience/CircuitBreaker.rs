//! # LibraryAir::Resilience::CircuitBreaker: fault isolation
//!
//! ## Contract
//!
//! - `new(<Name>, <Config>) -> Self`: creates a `Closed` breaker with zeroed
//!   counters and a broadcast channel (capacity 1000) for `CircuitEvent`.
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
//!   `TimeoutSecs` elapsed since the last failure and returns `true`; returns
//!   whether the state is `HalfOpen` otherwise.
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

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::{Duration, Instant},
};

use tokio::sync::{RwLock, broadcast};

use crate::dev_log;

use super::{
	CircuitBreakerConfig::CircuitBreakerConfig,
	CircuitEvent::Struct as CircuitEvent,
	CircuitState::Enum as CircuitState,
	CircuitStatistics::CircuitStatistics,
};

/// Circuit breaker for fault isolation with state consistency validation and
/// event publishing.
#[derive(Debug)]
pub struct CircuitBreaker {

	/// Breaker name used in events and errors.
	Name:String,

	/// Current state behind an async read/write lock. Transitions are a
	/// check-then-publish-then-write sequence over a three-variant enum, not
	/// a scalar swap, so the lock stays.
	State:Arc<RwLock<CircuitState>>,

	/// Configured thresholds and recovery timeout.
	Config:CircuitBreakerConfig,

	/// Failure count since the last reset.
	FailureCount:Arc<AtomicU32>,

	/// Success count in the current `HalfOpen` probe.
	SuccessCount:Arc<AtomicU32>,

	/// Instant of the most recent failure. `Option<Instant>` has no atomic
	/// representation, so it stays behind a lock.
	LastFailureTime:Arc<RwLock<Option<Instant>>>,

	/// Broadcast sender for state transition events.
	EventTx:Arc<broadcast::Sender<CircuitEvent>>,

	/// Number of completed state transitions.
	StateTransitionCounter:Arc<AtomicU32>,
}

impl CircuitBreaker {

	/// Create a `Closed` breaker with `name`, `Config` and a broadcast channel
	/// of capacity 1000 for events.
	pub fn new(name:String, Config:CircuitBreakerConfig) -> Self {
		let (EventTx, _) = broadcast::channel(1000);

		Self {
			Config,

			EventTx:Arc::new(EventTx),

			FailureCount:Arc::new(AtomicU32::new(0)),

			LastFailureTime:Arc::new(RwLock::new(None)),

			Name:name.clone(),

			State:Arc::new(RwLock::new(CircuitState::Closed)),

			StateTransitionCounter:Arc::new(AtomicU32::new(0)),

			SuccessCount:Arc::new(AtomicU32::new(0)),
		}
	}

	/// Return a clone of the event sender for subscribing to `CircuitEvent`s.
	pub fn GetEventTransmitter(&self) -> broadcast::Sender<CircuitEvent> {
		(*self.EventTx).clone()
	}

	/// Return the current state.
	pub async fn GetState(&self) -> CircuitState { *self.State.read().await }

	/// Validate state consistency across all counters.
	///
	/// # Errors
	///
	/// Returns `Err` when the state is `Closed` with non-zero successes or
	/// `HalfOpen` with successes at or above `SuccessThreshold`.
	pub async fn ValidateState(&self) -> Result<(), String> {
		let state = *self.State.read().await;

		let failures = self.FailureCount.load(Ordering::Acquire);

		let successes = self.SuccessCount.load(Ordering::Acquire);

		match state {
			CircuitState::Closed => {
				if successes != 0 {
					return Err(format!(
						"Inconsistent state: Closed but has {} successes",

						successes
					));
				}

				if failures >= self.Config.FailureThreshold {
					dev_log!(
						"resilience",

						"warn: [CircuitBreaker] State inconsistency: Closed \
						 but failure count ({}) >= threshold ({})",
						failures,

						self.Config.FailureThreshold
					);
				}
			},

			CircuitState::Open => {
				if failures < self.Config.FailureThreshold {
					dev_log!(
						"resilience",

						"warn: [CircuitBreaker] State inconsistency: Open but \
						 failure count ({}) < threshold ({})",
						failures,

						self.Config.FailureThreshold
					);
				}
			},

			CircuitState::HalfOpen => {
				if successes >= self.Config.SuccessThreshold {
					return Err(format!(
						"Inconsistent state: HalfOpen but has {} successes \
						 (should be Closed)",
						successes
					));
				}
			},
		}

		Ok(())
	}

	/// Move to `NewState` when the transition is allowed, publishing an event
	/// and validating consistency; same-state is a no-op.
	///
	/// # Errors
	///
	/// Returns `Err` for an invalid transition or a failed `ValidateState`.
	async fn TransitionState(
		&self,

		NewState:CircuitState,

		reason:&str,
	) -> Result<(), String> {
		let CurrentState = self.GetState().await;

		if CurrentState == NewState {
			// No transition needed
			return Ok(());
		}

		// Validate the proposed transition
		match (CurrentState, NewState) {
			(CircuitState::Closed, CircuitState::Open)

			| (CircuitState::HalfOpen, CircuitState::Open) => {

				// Valid transitions
			},

			(CircuitState::Open, CircuitState::HalfOpen) => {

				// Valid transition through recovery
			},

			(CircuitState::HalfOpen, CircuitState::Closed) => {

				// Valid recovery transition
			},

			_ => {
				return Err(format!(
					"Invalid state transition from {:?} to {:?} for {}",

					CurrentState, NewState, self.Name
				));
			},
		}

		// Publish state transition event
		let event = CircuitEvent {
			FromState:CurrentState,

			ToState:NewState,

			name:self.Name.clone(),

			reason:reason.to_string(),

			timestamp:crate::Utility::CurrentTimestamp(),
		};

		let _ = self.EventTx.send(event);

		// Transition state
		*self.State.write().await = NewState;

		// Increment transition counter
		self.StateTransitionCounter.fetch_add(1, Ordering::Relaxed);

		dev_log!(
			"resilience",

			"[CircuitBreaker] State transition for {}: {:?} -> {:?} (reason: \
			 {})",
			self.Name,

			CurrentState,

			NewState,

			reason
		);

		// Validate new state consistency
		self.ValidateState().await.map_err(|e| {
			dev_log!(
				"resilience",

				"error: [CircuitBreaker] State validation failed after \
				 transition: {}",
				e
			);

			e
		})?;

		Ok(())
	}

	/// Record a successful call; resets failures in `Closed` and closes the
	/// circuit from `HalfOpen` at `SuccessThreshold`.
	pub async fn RecordSuccess(&self) {
		let state = self.GetState().await;

		match state {
			CircuitState::Closed => {
				// Reset counters
				self.FailureCount.store(0, Ordering::Release);
			},

			CircuitState::HalfOpen => {
				// Increment success count
				let Count =
					self.SuccessCount.fetch_add(1, Ordering::AcqRel) + 1;

				if Count >= self.Config.SuccessThreshold {
					// Close the circuit
					let _ = self
						.TransitionState(
							CircuitState::Closed,

							"Success threshold reached",
						)
						.await;

					self.FailureCount.store(0, Ordering::Release);

					self.SuccessCount.store(0, Ordering::Release);
				}
			},

			_ => {},
		}
	}

	/// Record a failed call and update the last failure time; opens the circuit
	/// at `FailureThreshold` in `Closed`, or from `HalfOpen`.
	pub async fn RecordFailure(&self) {
		let State = self.GetState().await;

		*self.LastFailureTime.write().await = Some(Instant::now());

		match State {
			CircuitState::Closed => {
				// Increment failure count
				let Count =
					self.FailureCount.fetch_add(1, Ordering::AcqRel) + 1;

				if Count >= self.Config.FailureThreshold {
					// Open the circuit
					let _ = self
						.TransitionState(
							CircuitState::Open,

							"Failure threshold reached",
						)
						.await;

					self.SuccessCount.store(0, Ordering::Release);
				}
			},

			CircuitState::HalfOpen => {
				// Return to open state
				let _ = self
					.TransitionState(
						CircuitState::Open,

						"Failure in half-open state",
					)
					.await;

				self.SuccessCount.store(0, Ordering::Release);
			},

			_ => {},
		}
	}

	/// Return `true` when the circuit is `HalfOpen`, or when `Open` and
	/// `TimeoutSecs` have elapsed since the last failure (transitioning to
	/// `HalfOpen`).
	pub async fn AttemptRecovery(&self) -> bool {
		let state = self.GetState().await;

		if state != CircuitState::Open {
			return state == CircuitState::HalfOpen;
		}

		match *self.LastFailureTime.read().await {
			Some(last_failure) => {
				if last_failure.elapsed()

					>= Duration::from_secs(self.Config.TimeoutSecs)

				{
					let _ = self
						.TransitionState(
							CircuitState::HalfOpen,

							"Recovery timeout elapsed",
						)
						.await;

					self.SuccessCount.store(0, Ordering::Release);

					return true;
				}
			},

			None => {},
		}

		false
	}

	/// Return a snapshot of state and counters.
	pub async fn GetStatistics(&self) -> CircuitStatistics {
		CircuitStatistics {
			Failures:self.FailureCount.load(Ordering::Acquire),

			LastFailureTime:*self.LastFailureTime.read().await,

			Name:self.Name.clone(),

			State:self.GetState().await,

			StateTransitions:self
				.StateTransitionCounter
				.load(Ordering::Acquire),

			Successes:self.SuccessCount.load(Ordering::Acquire),
		}
	}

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

impl Clone for CircuitBreaker {

	/// Clone shares the state, counters, sender and config with the original.
	fn clone(&self) -> Self {
		Self {
			Config:self.Config.clone(),

			EventTx:self.EventTx.clone(),

			FailureCount:self.FailureCount.clone(),

			LastFailureTime:self.LastFailureTime.clone(),

			Name:self.Name.clone(),

			State:self.State.clone(),

			StateTransitionCounter:self.StateTransitionCounter.clone(),

			SuccessCount:self.SuccessCount.clone(),
		}
	}
}
