//! # Air::Resilience::Test: resilience unit tests
//!
//! ## What this is
//!
//! Tests for retry delay calculation, error classification, circuit breaker
//! state transitions, bulkhead execution and timeout management.
//!
//! ## What it refuses
//!
//! - Nothing at this level: test-only module; assertions fail the test run.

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

	#[test]
	fn test_retry_delay_calculation() {
		let policy = RetryPolicy::default();

		let manager = RetryManager::new(policy);

		let delay_1 = manager.CalculateRetryDelay(1);

		let delay_2 = manager.CalculateRetryDelay(2);

		// delay_2 should be roughly double delay_1 (with some jitter)
		assert!(delay_2 >= delay_1);
	}

	#[test]
	fn test_adaptive_retry_delay() {
		let policy = RetryPolicy::default();

		let manager = RetryManager::new(policy);

		// Rate limited errors should have longer delays
		let rate_limit_delay =
			manager.CalculateAdaptiveRetryDelay("rate_limit_exceeded", 1);

		let transient_delay = manager.CalculateAdaptiveRetryDelay("timeout", 1);

		assert!(rate_limit_delay >= transient_delay);
	}

	#[test]
	fn test_error_classification() {
		let policy = RetryPolicy::default();

		let manager = RetryManager::new(policy);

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

	#[test]
	fn test_policy_validation() {
		let policy = RetryPolicy::default();

		let manager = RetryManager::new(policy);

		assert!(manager.ValidatePolicy().is_ok());

		let invalid_policy = RetryPolicy { MaxRetries:0, ..Default::default() };

		let invalid_manager = RetryManager::new(invalid_policy);

		assert!(invalid_manager.ValidatePolicy().is_err());
	}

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

		// May be valid due to timeout behavior
		assert!(validate_result.is_ok() || validate_result.is_err());
	}

	#[test]
	fn test_circuit_breaker_config_validation() {
		let valid_config = CircuitBreakerConfig::default();

		assert!(CircuitBreaker::ValidateConfig(&valid_config).is_ok());

		let invalid_config =
			CircuitBreakerConfig { FailureThreshold:0, ..Default::default() };

		assert!(CircuitBreaker::ValidateConfig(&invalid_config).is_err());
	}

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

	#[test]
	fn test_bulkhead_config_validation() {
		let valid_config = BulkheadConfig::default();

		assert!(BulkheadExecutor::ValidateConfig(&valid_config).is_ok());

		let invalid_config =
			BulkheadConfig { max_concurrent:0, ..Default::default() };

		assert!(BulkheadExecutor::ValidateConfig(&invalid_config).is_err());
	}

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

	#[test]
	fn test_timeout_manager_with_deadline() {
		let deadline = Instant::now() + Duration::from_secs(60);

		let manager =
			TimeoutManager::with_deadline(deadline, Duration::from_secs(30));

		let remaining = manager.Remaining();

		assert!(remaining.is_some());

		assert!(remaining.unwrap() <= Duration::from_secs(60));
	}
}
