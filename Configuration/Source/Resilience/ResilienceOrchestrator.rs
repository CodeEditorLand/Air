//! # LibraryAir::Resilience::ResilienceOrchestrator: combined resilience
//!
//! ## Contract
//!
//! - `new(<RetryPolicy>) -> Self`: creates an orchestrator with empty breaker
//!   and bulkhead maps and a `RetryManager` for the policy.
//! - `GetCircuitBreaker(<Service>, <Config>) -> Arc<CircuitBreaker>`: returns
//!   the existing breaker for the service or inserts a new one; no config
//!   validation.
//! - `GetBulkhead(<Service>, <Config>) -> Arc<BulkheadExecutor>`: returns the
//!   existing bulkhead for the service or inserts a new one; no config
//!   validation.
//! - `GetAllCircuitBreakerStatistics() -> Vec<CircuitStatistics>` and
//!   `GetAllBulkheadStatistics() -> Vec<BulkheadStatistics>`: snapshots for all
//!   registered services.
//! - `ExecuteResilient(<Service>, <RetryPolicy>, <CircuitConfig>,
//!   <BulkheadConfig>, <Future>) -> Result<R, String>`: validates both configs,
//!   refuses an open circuit unless `AttemptRecovery` succeeds, runs the future
//!   through the bulkhead, records breaker outcomes, publishes `RetryEvent`s
//!   and retries while attempts remain, the error is retryable and the budget
//!   allows.
//! - `ValidateConfigurations(<RetryPolicy>, <CircuitConfig>, <BulkheadConfig>)
//!   -> Result<(), String>`: validates the orchestrator's retry policy, the
//!   circuit config, the bulkhead config and the bulkhead timeout (mechanism:
//!   `Result`).
//! - Redacts password/token/API-key/secret/Authorization/credit-card/SSN
//!   patterns in error text before it enters a `RetryEvent` or retry log.
//!
//! ## Limits
//!
//! - `GetCircuitBreaker` and `GetBulkhead` do not validate the config they are
//!   given; validation happens only in `ExecuteResilient` and
//!   `ValidateConfigurations`.
//! - `ExecuteResilient` checks the circuit state once before the retry loop,
//!   not before each retry.
//! - `ValidateConfigurations` ignores its `_RetryPolicy` argument and validates
//!   the orchestrator's own policy.
//! - `RedactSensitiveData` is best-effort regex substitution; it does not
//!   redact arbitrary secrets and skips a pattern that fails to compile.
//! - Retry budgets: the first `CanRetry` for a service inserts a budget and
//!   returns `false` without consuming an attempt.

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::dev_log;

use super::{
	BulkheadConfig::BulkheadConfig,
	BulkheadExecutor::BulkheadExecutor,
	BulkheadStatistics::Struct as BulkheadStatistics,
	CircuitBreaker::CircuitBreaker,
	CircuitBreakerConfig::CircuitBreakerConfig,
	CircuitState::Enum as CircuitState,
	CircuitStatistics::CircuitStatistics,
	Retry::{ErrorClass, RetryEvent, RetryManager, RetryPolicy},
	Timeout::TimeoutManager,
};

/// Orchestrator combining retry, circuit breaking and bulkhead limits.
pub struct ResilienceOrchestrator {

	/// Retry policy and per-service budgets.
	retry_manager:Arc<RetryManager>,

	/// Breakers keyed by service name.
	circuit_breakers:Arc<BBTreeMap<String, Arc<CircuitBreaker>>>,

	/// Bulkheads keyed by service name.
	bulkheads:Arc<BBTreeMap<String, Arc<BulkheadExecutor>>>,
}

impl ResilienceOrchestrator {

	/// Create an orchestrator with empty maps and a `RetryManager` for
	/// `retry_policy`.
	pub fn new(retry_policy:RetryPolicy) -> Self {
		Self {
			bulkheads:Arc::new(BBTreeMap::new()),

			circuit_breakers:Arc::new(BBTreeMap::new()),

			retry_manager:Arc::new(RetryManager::new(retry_policy)),
		}
	}

	/// Return the breaker for `service`, inserting one built from `config` when
	/// absent; the config is not validated.
	pub async fn GetCircuitBreaker(
		&self,

		service:&str,

		config:CircuitBreakerConfig,
	) -> Arc<CircuitBreaker> {
		let Candidate =
			Arc::new(CircuitBreaker::new(service.to_string(), config));

		let mut Chosen = Candidate.clone();

		let _ = self.circuit_breakers.update_or_insert(
			service.to_string(),

			Candidate,

			|_, Existing, _| {
				Chosen = Existing.clone();
			},
		);

		Chosen
	}

	/// Return the bulkhead for `service`, inserting one built from `config`
	/// when absent; the config is not validated.
	pub async fn GetBulkhead(
		&self,

		service:&str,

		config:BulkheadConfig,
	) -> Arc<BulkheadExecutor> {
		let Candidate =
			Arc::new(BulkheadExecutor::new(service.to_string(), config));

		let mut Chosen = Candidate.clone();

		let _ = self.bulkheads.update_or_insert(
			service.to_string(),

			Candidate,

			|_, Existing, _| {
				Chosen = Existing.clone();
			},
		);

		Chosen
	}

	/// Return statistics for every registered circuit breaker.
	pub async fn GetAllCircuitBreakerStatistics(
		&self,
	) -> Vec<CircuitStatistics> {
		let Breakers:Vec<Arc<CircuitBreaker>> = self
			.circuit_breakers
			.range_cloned::<String, _>(..)
			.map(|(_, Breaker)| Breaker)
			.collect();

		let mut stats = Vec::new();

		for breaker in Breakers {
			stats.push(breaker.GetStatistics().await);
		}

		stats
	}

	/// Return statistics for every registered bulkhead.
	pub async fn GetAllBulkheadStatistics(&self) -> Vec<BulkheadStatistics> {
		let Bulkheads:Vec<Arc<BulkheadExecutor>> = self
			.bulkheads
			.range_cloned::<String, _>(..)
			.map(|(_, Bulkhead)| Bulkhead)
			.collect();

		let mut stats = Vec::new();

		for bulkhead in Bulkheads {
			stats.push(bulkhead.GetStatistics().await);
		}

		stats
	}

	/// Execute `f` with circuit breaker, bulkhead, retry and event publishing.
	///
	/// # Errors
	///
	/// Returns `Err` for an invalid circuit or bulkhead config, an open circuit
	/// that `AttemptRecovery` refuses, or the final failed attempt after
	/// retries are exhausted or disallowed.
	pub async fn ExecuteResilient<F, R>(
		&self,

		service:&str,

		retry_policy:&RetryPolicy,

		circuit_config:CircuitBreakerConfig,

		bulkhead_config:BulkheadConfig,

		f:F,
	) -> Result<R, String>
	where
		F: Fn() -> std::pin::Pin<
			Box<dyn std::future::Future<Output = Result<R, String>> + Send>,

		>, {
		// Validate configurations
		match CircuitBreaker::ValidateConfig(&circuit_config) {
			Err(e) => {
				Compositional::Refused!(
					"Invalid circuit breaker config: {}",

					e
				);
			},

			Ok(_) => {},
		}

		match BulkheadExecutor::ValidateConfig(&bulkhead_config) {
			Err(e) => {
				Compositional::Refused!("Invalid bulkhead config: {}", e);
			},

			Ok(_) => {},
		}

		let breaker = self.GetCircuitBreaker(service, circuit_config).await;

		let bulkhead = self.GetBulkhead(service, bulkhead_config).await;

		// Check circuit state
		if breaker.GetState().await == CircuitState::Open {
			A!(Guard(
				breaker.AttemptRecovery().await,

				"Circuit breaker is open".to_string()
			));
		}

		// Execute with bulkhead protection and retry logic
		let mut Attempt = 0;

		let _LastError = "".to_string();

		loop {
			let result = bulkhead.Execute(f()).await;

			match result {
				Ok(Value) => {
					breaker.RecordSuccess().await;

					// Publish retry success event
					let Event = RetryEvent {
						Attempt,

						DelayMs:0,

						ErrorClass:ErrorClass::Unknown,

						ErrorMessage:None,

						Service:service.to_string(),

						Success:true,
					};

					self.retry_manager.PublishRetryEvent(Event);

					return Ok(Value);
				},

				Err(E) => {
					let ErrorClass = self.retry_manager.ClassifyError(&E);

					breaker.RecordFailure().await;

					// Publish retry failure event
					let Delay = self
						.retry_manager
						.CalculateAdaptiveRetryDelay(&E, Attempt);

					let Event = RetryEvent {
						Attempt,

						DelayMs:Delay.as_millis() as u64,

						ErrorClass,

						ErrorMessage:Some(self.RedactSensitiveData(&E)),

						Service:service.to_string(),

						Success:false,
					};

					self.retry_manager.PublishRetryEvent(Event);

					if Attempt < retry_policy.MaxRetries
						&& ErrorClass != ErrorClass::NonRetryable
						&& self.retry_manager.CanRetry(service).await
					{
						let Delay = self
							.retry_manager
							.CalculateAdaptiveRetryDelay(&E, Attempt);

						dev_log!(
							"resilience",

							"[ResilienceOrchestrator] Retrying {} (attempt \
							 {}/{}) after {:?}, error: {}",
							service,

							Attempt + 1,

							retry_policy.MaxRetries,

							Delay,

							self.RedactSensitiveData(&E)
						);

						tokio::time::sleep(Delay).await;

						Attempt += 1;
					} else {
						return Err(E);
					}
				},
			}
		}
	}

	/// Redact password/token/API-key/secret/Authorization/credit-card/SSN
	/// patterns in an error message.
	fn RedactSensitiveData(&self, message:&str) -> String {
		let mut redacted = message.to_string();

		// Redact common patterns - simplified to avoid escaping issues
		let patterns = vec![
			(r"(?i)password[=:]\S+", "password=[REDACTED]"),

			(r"(?i)token[=:]\S+", "token=[REDACTED]"),

			(r"(?i)(api|private)[_-]?key[=:]\S+", "api_key=[REDACTED]"),

			(r"(?i)secret[=:]\S+", "secret=[REDACTED]"),

			(
				r"(?i)authorization[=[:space:]]+Bearer[[:space:]]+\S+",

				"Authorization: Bearer [REDACTED]",
			),

			(r"(?i)credit[_-]?card[=:][\d-]+", "credit_card=[REDACTED]"),

			(r"(?i)ssn[=:][\d-]{9,11}", "ssn=[REDACTED]"),
		];

		for (pattern, replacement) in patterns {
			match regex::Regex::new(pattern) {
				Ok(re) => {
					redacted =
						re.replace_all(&redacted, replacement).to_string();
				},

				Err(_) => {},
			}
		}

		redacted
	}

	/// Validate the orchestrator's retry policy, the circuit config, the
	/// bulkhead config and the bulkhead timeout.
	///
	/// # Errors
	///
	/// Returns the first validation error as a message. The `_RetryPolicy`
	/// argument is ignored; the orchestrator's own policy is validated.
	pub fn ValidateConfigurations(
		&self,

		_RetryPolicy:&RetryPolicy,

		CircuitConfig:&CircuitBreakerConfig,

		BulkheadConfig:&BulkheadConfig,
	) -> Result<(), String> {
		self.retry_manager.ValidatePolicy()?;

		CircuitBreaker::ValidateConfig(CircuitConfig)?;

		BulkheadExecutor::ValidateConfig(BulkheadConfig)?;

		TimeoutManager::ValidateTimeout(Duration::from_secs(
			BulkheadConfig.timeout_secs,
		))?;

		Ok(())
	}
}

impl Clone for ResilienceOrchestrator {

	/// Clone shares the breaker and bulkhead maps and the retry manager.
	fn clone(&self) -> Self {
		Self {
			bulkheads:self.bulkheads.clone(),

			circuit_breakers:self.circuit_breakers.clone(),

			retry_manager:self.retry_manager.clone(),
		}
	}
}
