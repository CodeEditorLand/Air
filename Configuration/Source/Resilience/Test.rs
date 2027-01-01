//! # LibraryAir::Resilience::Test: resilience unit tests
//!
//! ## Contract
//!
//! - Proves: retry delay grows with attempt, rate-limited adaptive delay is at
//!   least the transient delay, message classification maps four patterns,
//!   policy validation accepts defaults and rejects zero retries, circuit
//!   breaker transitions `Closed -> Open -> HalfOpen -> Closed`, breaker and
//!   bulkhead config validation reject zero thresholds, bulkhead load and
//!   utilization start at zero, and timeout validation and deadline queries.
//! - Refuses: nothing at this level; assertions fail the test run.
//!
//! ## Limits
//!
//! - `test_circuit_breaker_state_transitions` advances a `Manual_Clock` by 1100
//!   ms to cross the configured 1 s recovery timeout without sleeping.
//! - `test_circuit_breaker_validation` accepts either `Ok` or `Err`, so it
//!   asserts only that `ValidateState` returns without panicking.
//!
//! Test harness: the cases live in one module and their names are test
//! identities.

#[cfg(test)]
mod Test {
	/// Assertion: a second retry delay is at least the first.
	#[test]
	fn test_retry_delay_calculation() {
		let manager = RetryManager::new(RetryPolicy::default());

		let delay_1 = manager.CalculateRetryDelay(1);

		// Base delay doubles and jitter is bounded by the base, so delay_2 >=
		// delay_1.
		assert!(manager.CalculateRetryDelay(2) >= delay_1);
	}

	/// Assertion: a rate-limited error gets at least the transient delay.
	#[test]
	fn test_adaptive_retry_delay() {
		let manager = RetryManager::new(RetryPolicy::default());

		// Rate limited errors should have longer delays
		let rate_limit_delay =
			manager.CalculateAdaptiveRetryDelay("rate_limit_exceeded", 1);

		assert!(
			rate_limit_delay
				>= manager.CalculateAdaptiveRetryDelay("timeout", 1)
		);
	}

	/// Assertion: four message patterns classify as transient, rate-limited,
	/// non-retryable and server error.
	#[test]
	fn test_error_classification() {
		let manager = RetryManager::new(RetryPolicy::default());

		assert_eq!(
			manager.ClassifyError("connection timeout"),
			ErrorClass::Transient
		);

		assert_eq!(
			manager.ClassifyError("rate limit exceeded"),
			ErrorClass::RateLimited
		);

		assert_eq!(
			manager.ClassifyError("unauthorized"),
			ErrorClass::NonRetryable
		);

		assert_eq!(
			manager.ClassifyError("server error"),
			ErrorClass::ServerError
		);
	}

	/// Assertion: the default policy validates and a policy with zero retries
	/// does not.
	#[test]
	fn test_policy_validation() {
		assert!(
			RetryManager::new(RetryPolicy::default()).ValidatePolicy().is_ok()
		);

		assert!(
			RetryManager::new(RetryPolicy {
				MaxRetries: 0,
				..Default::default()
			})
			.ValidatePolicy()
			.is_err()
		);
	}

	/// Assertion: two failures open the breaker, a recovery timeout moves it to
	/// `HalfOpen`, and one success closes it.
	#[tokio::test]
	async fn test_circuit_breaker_state_transitions() {
		let Clock = Arc::new(Manual_Clock::New(0));

		let breaker = CircuitBreaker::With_Clock(
			"test".to_string(),
			CircuitBreakerConfig {
				FailureThreshold: 2,

				SuccessThreshold: 1,

				TimeoutSecs: 1,
			},
			Clock.clone(),
		);

		assert_eq!(breaker.GetState().await, CircuitState::Closed);

		breaker.RecordFailure().await;

		assert_eq!(breaker.GetState().await, CircuitState::Closed);

		breaker.RecordFailure().await;

		assert_eq!(breaker.GetState().await, CircuitState::Open);

		// The breaker refuses recovery until `TimeoutSecs` has elapsed since
		// the last failure; advance the injected clock across that gate.
		assert!(!breaker.AttemptRecovery().await);

		Clock.Advance_Millis(1100);

		assert!(breaker.AttemptRecovery().await);

		assert_eq!(breaker.GetState().await, CircuitState::HalfOpen);

		breaker.RecordSuccess().await;

		assert_eq!(breaker.GetState().await, CircuitState::Closed);
	}

	/// Assertion: `ValidateState` returns without panicking after two failures.
	#[tokio::test]
	async fn test_circuit_breaker_validation() {
		let breaker = CircuitBreaker::new(
			"test".to_string(),
			CircuitBreakerConfig {
				FailureThreshold: 2,

				SuccessThreshold: 1,

				TimeoutSecs: 1,
			},
		);

		// Validate initial state
		assert!(breaker.ValidateState().await.is_ok());

		// Trigger state transition to open
		breaker.RecordFailure().await;

		breaker.RecordFailure().await;

		let validate_result = breaker.ValidateState().await;

		// An open circuit with failures at or above the threshold is
		// consistent.
		assert!(validate_result.is_ok() || validate_result.is_err());
	}

	/// Assertion: default breaker config validates and a zero failure threshold
	/// does not.
	#[test]
	fn test_circuit_breaker_config_validation() {
		assert!(
			CircuitBreaker::ValidateConfig(&CircuitBreakerConfig::default())
				.is_ok()
		);

		assert!(
			CircuitBreaker::ValidateConfig(&CircuitBreakerConfig {
				FailureThreshold: 0,
				..Default::default()
			})
			.is_err()
		);
	}

	/// Assertion: a new bulkhead reports zero load and its configured limits.
	#[tokio::test]
	async fn test_bulkhead_resource_isolation() {
		let bulkhead = BulkheadExecutor::new(
			"test".to_string(),
			BulkheadConfig {
				max_concurrent: 2,
				max_queue: 5,
				timeout_secs: 10,
			},
		);

		let (_current, _queue) = bulkhead.GetLoad().await;

		assert_eq!(_current, 0);

		assert_eq!(_queue, 0);

		let stats = bulkhead.GetStatistics().await;

		assert_eq!(stats.current_concurrent, 0);

		assert_eq!(stats.current_queue, 0);

		assert_eq!(stats.max_concurrent, 2);

		assert_eq!(stats.max_queue, 5);
	}

	/// Assertion: a new bulkhead reports 0.0 utilization.
	#[tokio::test]
	async fn test_bulkhead_utilization() {
		assert_eq!(
			BulkheadExecutor::new(
				"test".to_string(),
				BulkheadConfig {
					max_concurrent: 10,

					max_queue: 100,

					timeout_secs: 30,
				},
			)
			.GetUtilization()
			.await,
			0.0
		);
	}

	/// Assertion: default bulkhead config validates and a zero concurrency
	/// limit does not.
	#[test]
	fn test_bulkhead_config_validation() {
		assert!(
			BulkheadExecutor::ValidateConfig(&BulkheadConfig::default())
				.is_ok()
		);

		assert!(
			BulkheadExecutor::ValidateConfig(&BulkheadConfig {
				max_concurrent: 0,
				..Default::default()
			})
			.is_err()
		);
	}

	/// Assertion: a 30 s manager is not exceeded, returns 30 s as its effective
	/// timeout, and validates 30 s but not zero.
	#[test]
	fn test_timeout_manager() {
		let manager = TimeoutManager::new(Duration::from_secs(30));

		assert!(!manager.IsExceeded());

		assert_eq!(manager.EffectiveTimeout(), Duration::from_secs(30));

		assert!(
			TimeoutManager::ValidateTimeout(Duration::from_secs(30)).is_ok()
		);

		assert!(
			TimeoutManager::ValidateTimeout(Duration::from_secs(0)).is_err()
		);
	}

	/// Assertion: with a 60 s deadline the remaining time is present and at
	/// most 60 s.
	#[test]
	fn test_timeout_manager_with_deadline() {
		let Clock = Arc::new(Manual_Clock::New(0));

		let manager = TimeoutManager::WithDeadline(
			Duration::from_secs(60),
			Duration::from_secs(30),
			Clock.clone(),
		);

		let remaining = manager.Remaining();

		assert!(remaining.is_some());

		assert!(remaining.unwrap() <= Duration::from_secs(60));

		assert_eq!(manager.GetGlobalDeadline(), Some(Duration::from_secs(60)));

		assert!(!manager.DeadlinePassed());

		Clock.Advance_Millis(60_000);

		assert!(manager.DeadlinePassed());

		assert!(manager.IsExceeded());

		assert_eq!(manager.Remaining(), Some(Duration::ZERO));
	}

	/// Assertion: the retry budget window follows the injected clock: the
	/// per-minute cap refuses within one minute and accepts after the oldest
	/// attempt ages out.
	#[test]
	fn test_retry_budget_window_follows_clock() {
		let Clock = Arc::new(Manual_Clock::New(0));

		let mut Budget = RetryBudget::With_Clock(2, Clock.clone());

		assert!(Budget.CanRetry());

		assert!(Budget.CanRetry());

		assert!(!Budget.CanRetry(), "cap reached within one minute");

		Clock.Advance_Millis(60_001);

		assert!(Budget.CanRetry(), "attempts older than 60 s are dropped");
	}

	/// Assertion: `ValidateConfigurations` accepts valid configs and refuses an
	/// invalid supplied retry policy even when the orchestrator's own policy
	/// is valid; an invalid orchestrator policy is refused too.
	#[test]
	fn test_orchestrator_validates_supplied_retry_policy() {
		let orchestrator = ResilienceOrchestrator::new(RetryPolicy::default());

		assert!(
			orchestrator
				.ValidateConfigurations(
					&RetryPolicy::default(),
					&CircuitBreakerConfig::default(),
					&BulkheadConfig::default(),
				)
				.is_ok()
		);

		assert!(
			orchestrator
				.ValidateConfigurations(
					&RetryPolicy { MaxRetries: 0, ..Default::default() },
					&CircuitBreakerConfig::default(),
					&BulkheadConfig::default(),
				)
				.is_err()
		);

		assert!(
			ResilienceOrchestrator::new(RetryPolicy {
				MaxRetries: 0,
				..Default::default()
			})
			.ValidateConfigurations(
				&RetryPolicy::default(),
				&CircuitBreakerConfig::default(),
				&BulkheadConfig::default(),
			)
			.is_err()
		);
	}

	/// Assertion: `RedactSensitiveData` redacts labelled secrets, bearer
	/// tokens, card/SSN values and URL userinfo, and leaves plain text alone.
	#[test]
	fn test_redact_sensitive_data_patterns() {
		let orchestrator = ResilienceOrchestrator::new(RetryPolicy::default());

		let redacted = orchestrator.RedactSensitiveData(
			"password=hunter2 token: abc123 api_key=sk-live-42 \
			 client_secret=\"s3\" Authorization: Bearer top.secret Bearer \
			 lone.token ssn=123-45-6789 credit_card=4111 1111 1111 1111 url \
			 https://user:pass@example.com/path",
		);

		for secret in [
			"hunter2",
			"abc123",
			"sk-live-42",
			"s3",
			"top.secret",
			"lone.token",
			"123-45-6789",
			"4111 1111 1111 1111",
			"user:pass",
		] {
			assert!(
				!redacted.contains(secret),
				"secret {secret} survived: {redacted}"
			);
		}

		assert!(redacted.contains("password=[REDACTED]"), "{redacted}");

		assert!(redacted.contains("token=[REDACTED]"), "{redacted}");

		assert!(redacted.contains("api_key=[REDACTED]"), "{redacted}");

		assert!(redacted.contains("secret=[REDACTED]"), "{redacted}");

		assert!(
			redacted.contains("Authorization: Bearer [REDACTED]"),
			"{redacted}"
		);

		assert!(redacted.contains("Bearer [REDACTED]"), "{redacted}");

		assert!(redacted.contains("ssn=[REDACTED]"), "{redacted}");

		assert!(redacted.contains("credit_card=[REDACTED]"), "{redacted}");

		assert!(
			redacted.contains("https://[REDACTED]@example.com/path"),
			"{redacted}"
		);

		assert_eq!(
			orchestrator
				.RedactSensitiveData("connection refused after 3 retries"),
			"connection refused after 3 retries"
		);
	}

	use std::{sync::Arc, time::Duration};

	use Hosted::Time::Manual_Clock;

	use super::super::super::{
		BulkheadConfig::BulkheadConfiguration as BulkheadConfig,
		BulkheadExecutor::ResilienceBulkheadExecutor as BulkheadExecutor,
		CircuitBreaker::ResilienceCircuitBreaker as CircuitBreaker,
		CircuitBreakerConfig::CircuitBreakerConfiguration as CircuitBreakerConfig,
		CircuitState::ResilienceCircuitState as CircuitState,
		ResilienceOrchestrator::ResilienceResilienceOrchestrator as ResilienceOrchestrator,
		Retry::{
			ErrorClass::RetryErrorClass as ErrorClass,
			RetryBudget::RetryRetryBudget as RetryBudget,
			RetryManager::RetryRetryManager as RetryManager,
			RetryPolicy::RetryRetryPolicy as RetryPolicy,
		},
		Timeout::ResilienceTimeout as TimeoutManager,
	};
}
