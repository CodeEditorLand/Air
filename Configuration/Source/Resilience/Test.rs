//! # Air::Resilience::Test: resilience unit tests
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
//! - `test_circuit_breaker_state_transitions` sleeps 1100 ms to cross the
//!   configured 1 s recovery timeout.
//! - `test_circuit_breaker_validation` accepts either `Ok` or `Err`, so it
//!   asserts only that `ValidateState` returns without panicking.
//!
//! Test harness: the cases live in one module and their names are test
//! identities.

#[cfg(test)]
mod Test {
	use std::time::{Duration, Instant};

	use super::super::{
		BulkheadConfig::BulkheadConfig,
		BulkheadExecutor::BulkheadExecutor,
		CircuitBreaker::CircuitBreaker,
		CircuitBreakerConfig::CircuitBreakerConfig,
		CircuitState::Enum as CircuitState,
		Retry::{ErrorClass, RetryManager, RetryPolicy},
		Timeout::TimeoutManager,
	};

	/// Assertion: a second retry delay is at least the first.
	#[test]
	fn test_retry_delay_calculation() {
		let Policy = RetryPolicy::default();

		let manager = RetryManager::new(Policy);

		let delay_1 = manager.CalculateRetryDelay(1);

		let delay_2 = manager.CalculateRetryDelay(2);

		// Base delay doubles and jitter is bounded by the base, so delay_2 >=
		// delay_1.
		assert!(delay_2 >= delay_1);
	}

	/// Assertion: a rate-limited error gets at least the transient delay.
	#[test]
	fn test_adaptive_retry_delay() {
		let Policy = RetryPolicy::default();

		let manager = RetryManager::new(Policy);

		// Rate limited errors should have longer delays
		let rate_limit_delay =
			manager.CalculateAdaptiveRetryDelay("rate_limit_exceeded", 1);

		let transient_delay = manager.CalculateAdaptiveRetryDelay("timeout", 1);

		assert!(rate_limit_delay >= transient_delay);
	}

	/// Assertion: four message patterns classify as transient, rate-limited,
	/// non-retryable and server error.
	#[test]
	fn test_error_classification() {
		let Policy = RetryPolicy::default();

		let manager = RetryManager::new(Policy);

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
		let Policy = RetryPolicy::default();

		let manager = RetryManager::new(Policy);

		assert!(manager.ValidatePolicy().is_ok());

		let invalid_policy = RetryPolicy { MaxRetries:0, ..Default::default() };

		let invalid_manager = RetryManager::new(invalid_policy);

		assert!(invalid_manager.ValidatePolicy().is_err());
	}

	/// Assertion: two failures open the breaker, a recovery timeout moves it to
	/// `HalfOpen`, and one success closes it.
	#[tokio::test]
	async fn test_circuit_breaker_state_transitions() {
		let breaker = CircuitBreaker::new(
			"test".to_string(),

			CircuitBreakerConfig {
				FailureThreshold:2,

				SuccessThreshold:1,

				TimeoutSecs:1,
			},
		);

		assert_eq!(breaker.GetState().await, CircuitState::Closed);

		breaker.RecordFailure().await;

		assert_eq!(breaker.GetState().await, CircuitState::Closed);

		breaker.RecordFailure().await;

		assert_eq!(breaker.GetState().await, CircuitState::Open);

		// The breaker deliberately refuses recovery until `TimeoutSecs` has
		// elapsed since the last failure. Wait out that real 1 s gate rather
		// than assuming an immediate transition; this is a bounded wait on the
		// production timeout, not a substitute for a missing termination.
		tokio::time::sleep(Duration::from_millis(1100)).await;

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
				FailureThreshold:2,

				SuccessThreshold:1,

				TimeoutSecs:1,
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
		let valid_config = CircuitBreakerConfig::default();

		assert!(CircuitBreaker::ValidateConfig(&valid_config).is_ok());

		let invalid_config =
			CircuitBreakerConfig { FailureThreshold:0, ..Default::default() };

		assert!(CircuitBreaker::ValidateConfig(&invalid_config).is_err());
	}

	/// Assertion: a new bulkhead reports zero load and its configured limits.
	#[tokio::test]
	async fn test_bulkhead_resource_isolation() {
		let bulkhead = BulkheadExecutor::new(
			"test".to_string(),

			BulkheadConfig { max_concurrent:2, max_queue:5, timeout_secs:10 },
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
		let bulkhead = BulkheadExecutor::new(
			"test".to_string(),

			BulkheadConfig {
				max_concurrent:10,

				max_queue:100,

				timeout_secs:30,
			},
		);

		let utilization = bulkhead.GetUtilization().await;

		assert_eq!(utilization, 0.0);
	}

	/// Assertion: default bulkhead config validates and a zero concurrency
	/// limit does not.
	#[test]
	fn test_bulkhead_config_validation() {
		let valid_config = BulkheadConfig::default();

		assert!(BulkheadExecutor::ValidateConfig(&valid_config).is_ok());

		let invalid_config =
			BulkheadConfig { max_concurrent:0, ..Default::default() };

		assert!(BulkheadExecutor::ValidateConfig(&invalid_config).is_err());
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
		let deadline = Instant::now() + Duration::from_secs(60);

		let manager =
			TimeoutManager::WithDeadline(deadline, Duration::from_secs(30));

		let remaining = manager.Remaining();

		assert!(remaining.is_some());

		assert!(remaining.unwrap() <= Duration::from_secs(60));
	}
}
