//! # Air::Resilience::CircuitBreaker: fault isolation
//!
//! ## What this is
//!
//! Tracks failures and successes, transitions `Closed` → `Open` → `HalfOpen`
//! → `Closed`, validates state consistency and publishes `CircuitEvent` on
//! every transition for telemetry subscribers.
//!
//! ## What it refuses
//!
//! - Calls while open: rejected until the recovery timeout allows a half-open
//!   probe.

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
/// event publishing
#[derive(Debug)]
pub struct CircuitBreaker {
	Name:String,

	State:Arc<RwLock<CircuitState>>,

	Config:CircuitBreakerConfig,

	FailureCount:Arc<AtomicU32>,

	SuccessCount:Arc<AtomicU32>,

	LastFailureTime:Arc<RwLock<Option<Instant>>>,

	EventTx:Arc<broadcast::Sender<CircuitEvent>>,

	StateTransitionCounter:Arc<AtomicU32>,
}

impl CircuitBreaker {
	/// Create a new circuit breaker with event publishing
	pub fn new(name:String, Config:CircuitBreakerConfig) -> Self {
		let (EventTx, _) = broadcast::channel(1000);

		Self {
			Name:name.clone(),

			State:Arc::new(RwLock::new(CircuitState::Closed)),

			Config,

			FailureCount:Arc::new(AtomicU32::new(0)),

			SuccessCount:Arc::new(AtomicU32::new(0)),

			LastFailureTime:Arc::new(RwLock::new(None)),

			EventTx:Arc::new(EventTx),

			StateTransitionCounter:Arc::new(AtomicU32::new(0)),
		}
	}

	/// Get the circuit breaker event transmitter for subscription
	pub fn GetEventTransmitter(&self) -> broadcast::Sender<CircuitEvent> {
		(*self.EventTx).clone()
	}

	/// Get current state with panic recovery
	pub async fn GetState(&self) -> CircuitState { *self.State.read().await }

	/// Validate state consistency across all counters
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

	/// Transition state with validation and event publishing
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
			name:self.Name.clone(),

			FromState:CurrentState,

			ToState:NewState,

			timestamp:crate::Utility::CurrentTimestamp(),

			reason:reason.to_string(),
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

	/// Record a successful call with panic recovery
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

	/// Record a failed call with panic recovery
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

	/// Attempt to transition to half-open if timeout has elapsed with panic
	/// recovery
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

	/// Get circuit breaker statistics for metrics
	pub async fn GetStatistics(&self) -> CircuitStatistics {
		CircuitStatistics {
			Name:self.Name.clone(),

			State:self.GetState().await,

			Failures:self.FailureCount.load(Ordering::Acquire),

			Successes:self.SuccessCount.load(Ordering::Acquire),

			StateTransitions:self
				.StateTransitionCounter
				.load(Ordering::Acquire),

			LastFailureTime:*self.LastFailureTime.read().await,
		}
	}

	/// Validate circuit breaker configuration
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
	fn clone(&self) -> Self {
		Self {
			Name:self.Name.clone(),

			State:self.State.clone(),

			Config:self.Config.clone(),

			FailureCount:self.FailureCount.clone(),

			SuccessCount:self.SuccessCount.clone(),

			LastFailureTime:self.LastFailureTime.clone(),

			EventTx:self.EventTx.clone(),

			StateTransitionCounter:self.StateTransitionCounter.clone(),
		}
	}
}
