//! # Air::Resilience::Retry: backoff retry with jitter and budgets
//!
//! ## Contract
//!
//! - `ErrorClass { Transient, NonRetryable, RateLimited, ServerError, Unknown
//!   }`: error classification.
//! - `RetryPolicy { MaxRetries, InitialIntervalMs, MaxIntervalMs,
//!   BackoffMultiplier, JitterFactor, BudgetPerMinute, ErrorClassification }`:
//!   serializable retry settings; `Default` uses 3 retries, 1000 ms initial,
//!   32000 ms max, 2.0 multiplier, 0.1 jitter, 100 calls/min and eleven
//!   message-pattern entries.
//! - `RetryEvent { Service, Attempt, ErrorClass, DelayMs, Success, ErrorMessage
//!   }`: serializable telemetry event.
//! - `RetryManager::new(<Policy>) -> Self`: creates a manager with an empty
//!   budget map and a broadcast channel (capacity 1000) for `RetryEvent`.
//! - `CalculateRetryDelay(<Attempt>) -> Duration`: exponential backoff with
//!   jitter, capped at `MaxIntervalMs`; attempt 0 returns zero.
//! - `CalculateAdaptiveRetryDelay(<ErrorType>, <Attempt>) -> Duration`: looks
//!   up `ErrorType` in `ErrorClassification` and chooses 5 s per attempt for
//!   rate limits, `InitialIntervalMs * 2^attempt` for server errors, backoff
//!   for transient errors and 100 ms otherwise.
//! - `ClassifyError(<Message>) -> ErrorClass`: case-insensitive substring match
//!   over `ErrorClassification` keys with `_` treated as a space; `Unknown`
//!   when none matches.
//! - `CanRetry(<Service>) -> bool`: returns whether the per-service budget
//!   allows another attempt; a newly inserted service budget returns `false`
//!   without recording an attempt.
//! - `PublishRetryEvent(<RetryEvent>)`: sends the event on the broadcast
//!   channel, ignoring the absence of subscribers.
//! - `ValidatePolicy() -> Result<(), String>`: refuses zero retries, zero or
//!   inverted intervals, a multiplier at or below 1.0, a jitter outside 0..=1
//!   and a zero budget (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `ClassifyError` iterates a `HashMap`, so overlapping patterns (for example
//!   `timeout` and `gateway_timeout`) resolve in unspecified order.
//! - `CalculateAdaptiveRetryDelay` looks up the exact message key, not the
//!   classified error, and can overflow `u32`/`u64` for large attempts.
//! - `CanRetry` records an attempt only when the service budget already exists.
//! - `ValidatePolicy` accepts a NaN `JitterFactor` because both comparisons
//!   return `false`.
//! - No retry loop here; `ResilienceOrchestrator::ExecuteResilient` owns it.
//!
//! Cohesive mechanism: `RetryPolicy`, `RetryManager`, `RetryEvent` and
//! `ErrorClass` share the budget map and event channel.
//! Implementation detail: `RetryBudget` is used only by
//! `RetryManager::CanRetry`.

use std::{
	collections::HashMap,
	sync::Arc,
	time::{Duration, Instant},
};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::broadcast;

use crate::dev_log;

/// Error classification for adaptive retry policies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorClass {

	/// Transient: network timeouts, temporary failures.
	Transient,

	/// Non-retryable: authentication errors, invalid requests.
	NonRetryable,

	/// Rate-limited: 429 Too Many Requests.
	RateLimited,

	/// Server errors: 500-599.
	ServerError,

	/// Unrecognised error pattern.
	Unknown,
}

/// Retry policy configuration - controls all delay and budget parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {

	/// Maximum retries after the first attempt; default 3.
	pub MaxRetries:u32,

	/// Initial backoff interval in milliseconds; default 1000.
	pub InitialIntervalMs:u64,

	/// Upper bound on the backoff base in milliseconds; default 32000.
	pub MaxIntervalMs:u64,

	/// Multiplier applied per attempt; default 2.0.
	pub BackoffMultiplier:f64,

	/// Jitter fraction 0-1 of the base delay added randomly; default 0.1.
	pub JitterFactor:f64,

	/// Maximum attempts per minute per service; default 100.
	pub BudgetPerMinute:u32,

	/// Map from message pattern to error class.
	pub ErrorClassification:HashMap<String, ErrorClass>,
}

impl Default for RetryPolicy {

	/// Return the default policy: 3 retries, 1000-32000 ms, multiplier 2.0,
	/// 0.1 jitter, 100 attempts/min and the built-in classifications.
	fn default() -> Self {
		let mut ErrorClassification = HashMap::new();

		ErrorClassification
			.insert("timeout".to_string(), ErrorClass::Transient);

		ErrorClassification
			.insert("connection_refused".to_string(), ErrorClass::Transient);

		ErrorClassification
			.insert("connection_reset".to_string(), ErrorClass::Transient);

		ErrorClassification
			.insert("rate_limit_exceeded".to_string(), ErrorClass::RateLimited);

		ErrorClassification.insert(
			"authentication_failed".to_string(),

			ErrorClass::NonRetryable,
		);

		ErrorClassification
			.insert("unauthorized".to_string(), ErrorClass::NonRetryable);

		ErrorClassification
			.insert("not_found".to_string(), ErrorClass::NonRetryable);

		ErrorClassification
			.insert("server_error".to_string(), ErrorClass::ServerError);

		ErrorClassification.insert(
			"internal_server_error".to_string(),

			ErrorClass::ServerError,
		);

		ErrorClassification
			.insert("service_unavailable".to_string(), ErrorClass::ServerError);

		ErrorClassification
			.insert("gateway_timeout".to_string(), ErrorClass::Transient);

		Self {
			BackoffMultiplier:2.0,

			BudgetPerMinute:100,

			ErrorClassification,

			InitialIntervalMs:1000,

			JitterFactor:0.1,

			MaxIntervalMs:32000,

			MaxRetries:3,
		}
	}
}

/// Per-service retry budget: tracks attempt timestamps and enforces the
/// calls-per-minute cap from `RetryPolicy::BudgetPerMinute`.
#[derive(Debug, Clone)]
struct RetryBudget {

	/// Timestamps of attempts within the last minute.
	Attempts:Vec<Instant>,

	/// Maximum attempts allowed per minute.
	MaxPerMinute:u32,
}

impl RetryBudget {

	/// Create an empty budget allowing `MaxPerMinute` attempts per minute.
	fn new(MaxPerMinute:u32) -> Self {
		Self { Attempts:Vec::new(), MaxPerMinute }
	}

	/// Drop attempts older than 60 s; record now and return `true` when under
	/// the cap, otherwise return `false`.
	fn CanRetry(&mut self) -> bool {
		let Now = Instant::now();

		let OneMinuteAgo = Now - Duration::from_secs(60);

		self.Attempts.retain(|&attempt| attempt > OneMinuteAgo);

		if self.Attempts.len() < self.MaxPerMinute as usize {
			self.Attempts.push(Now);

			true
		} else {
			false
		}
	}
}

/// Telemetry event published after every retry attempt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryEvent {

	/// Service name the attempt belongs to.
	pub Service:String,

	/// Zero-based attempt number.
	pub Attempt:u32,

	/// Classification of the error, if any.
	pub ErrorClass:ErrorClass,

	/// Delay before the next retry in milliseconds.
	pub DelayMs:u64,

	/// Whether the attempt succeeded.
	pub Success:bool,

	/// Redacted error message, if any.
	pub ErrorMessage:Option<String>,
}

/// Applies `RetryPolicy`: computes delays, tracks budgets per service,
/// classifies errors, and publishes `RetryEvent`s.
#[derive(Debug)]
pub struct RetryManager {

	/// Policy used for delays, classification and budgets.
	Policy:RetryPolicy,

	/// Per-service budgets keyed by service name.
	Budgets:Arc<BBTreeMap<String, RetryBudget>>,

	/// Broadcast sender for retry events.
	EventTx:Arc<broadcast::Sender<RetryEvent>>,
}

impl RetryManager {

	/// Create a manager for `Policy` with an empty budget map and an event
	/// channel of capacity 1000.
	pub fn new(Policy:RetryPolicy) -> Self {
		let (EventTx, _) = broadcast::channel(1000);

		Self {
			Budgets:Arc::new(BBTreeMap::new()),

			EventTx:Arc::new(EventTx),

			Policy,
		}
	}

	/// Return a clone of the event sender for subscribing to `RetryEvent`s.
	pub fn GetEventTransmitter(&self) -> broadcast::Sender<RetryEvent> {
		(*self.EventTx).clone()
	}

	/// Exponential backoff with jitter: `base * multiplier^(attempt-1)` capped
	/// at `MaxIntervalMs`, plus up to `base * JitterFactor` of random jitter;
	/// attempt 0 returns zero.
	pub fn CalculateRetryDelay(&self, Attempt:u32) -> Duration {
		if Attempt == 0 {
			return Duration::from_millis(0);
		}

		let BaseDelay = (self.Policy.InitialIntervalMs as f64
			* self.Policy.BackoffMultiplier.powi(Attempt as i32 - 1))
		.min(self.Policy.MaxIntervalMs as f64) as u64;

		let RandomJitter = (rand::random::<f64>()
			* ((BaseDelay as f64 * self.Policy.JitterFactor) as u64) as f64)
			as u64;

		Duration::from_millis(BaseDelay + RandomJitter)
	}

	/// Look up `ErrorType` in `ErrorClassification` and return the delay for
	/// that class: `(attempt + 1) * 5 s` for `RateLimited`,
	/// `InitialIntervalMs * 2^attempt` capped at `MaxIntervalMs` for
	/// `ServerError`, `CalculateRetryDelay` for `Transient`, and 100 ms for
	/// `NonRetryable` or `Unknown`.
	pub fn CalculateAdaptiveRetryDelay(
		&self,

		ErrorType:&str,

		attempt:u32,
	) -> Duration {
		let Class = self
			.Policy
			.ErrorClassification
			.get(ErrorType)
			.copied()
			.unwrap_or(ErrorClass::Unknown);

		match Class {
			ErrorClass::RateLimited => {
				Duration::from_millis(((attempt + 1) * 5000) as u64)
			},

			ErrorClass::ServerError => {
				let BaseDelay =
					self.Policy.InitialIntervalMs * 2_u64.pow(attempt);

				Duration::from_millis(BaseDelay.min(self.Policy.MaxIntervalMs))
			},

			ErrorClass::Transient => self.CalculateRetryDelay(attempt),

			ErrorClass::NonRetryable | ErrorClass::Unknown => {
				Duration::from_millis(100)
			},
		}
	}

	/// Return the first `ErrorClassification` entry whose key (with `_` as a
	/// space) is a case-insensitive substring of `ErrorMessage`, or `Unknown`
	/// when none matches.
	pub fn ClassifyError(&self, ErrorMessage:&str) -> ErrorClass {
		// Normalize separators so human-readable messages ("rate limit
		// exceeded") and identifier-style keys ("rate_limit_exceeded") match
		// the same classification pattern.
		let Lower = ErrorMessage.to_lowercase().replace('_', " ");

		for (pattern, class) in &self.Policy.ErrorClassification {
			if Lower.contains(&pattern.to_lowercase().replace('_', " ")) {
				return *class;
			}
		}

		ErrorClass::Unknown
	}

	/// Return whether the service budget allows another attempt; inserts a
	/// budget for an unseen service and returns `false` without recording an
	/// attempt on that call.
	pub async fn CanRetry(&self, service:&str) -> bool {
		let mut Allowed = false;

		let _ = self.Budgets.update_or_insert(
			service.to_string(),

			RetryBudget::new(self.Policy.BudgetPerMinute),

			|_, Budget, _| {
				Allowed = Budget.CanRetry();
			},
		);

		Allowed
	}

	/// Send `event` on the broadcast channel, ignoring the absence of
	/// subscribers.
	pub fn PublishRetryEvent(&self, event:RetryEvent) {
		let _ = self.EventTx.send(event);
	}

	/// Validate the policy fields.
	///
	/// # Errors
	///
	/// Returns a message for the first invalid field: zero retries, zero or
	/// inverted intervals, a multiplier at or below 1.0, a jitter outside
	/// 0..=1 or a zero budget.
	pub fn ValidatePolicy(&self) -> Result<(), String> {
		if self.Policy.MaxRetries == 0 {
			return Err("MaxRetries must be greater than 0".to_string());
		}

		if self.Policy.InitialIntervalMs == 0 {
			return Err("InitialIntervalMs must be greater than 0".to_string());
		}

		if self.Policy.InitialIntervalMs > self.Policy.MaxIntervalMs {
			return Err("InitialIntervalMs cannot be greater than \
			            MaxIntervalMs"
				.to_string());
		}

		if self.Policy.BackoffMultiplier <= 1.0 {
			return Err(
				"BackoffMultiplier must be greater than 1.0".to_string()
			);
		}

		if self.Policy.JitterFactor < 0.0 || self.Policy.JitterFactor > 1.0 {
			return Err("JitterFactor must be between 0 and 1".to_string());
		}

		if self.Policy.BudgetPerMinute == 0 {
			return Err("BudgetPerMinute must be greater than 0".to_string());
		}

		Ok(())
	}
}
