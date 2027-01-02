//! # LibraryAir::Resilience::ResilienceOrchestrator::Get::ExecuteResilient: execute `f` with circuit breaker, bulkhead, retry and event publishing

impl ResilienceResilienceOrchestrator {
	/// Execute `f` with circuit breaker, bulkhead, retry and event publishing.
	///
	/// # Errors
	///
	/// Returns `Err` for an invalid circuit or bulkhead config, an open circuit
	/// that `AttemptRecovery` refuses, or the final failed attempt after
	/// retries are exhausted or disallowed.
	pub async fn ExecuteResilient<F, R>(
		&self,

		service: &str,

		retry_policy: &RetryPolicy,

		circuit_config: CircuitBreakerConfig,

		bulkhead_config: BulkheadConfig,

		f: F,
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

						DelayMs: 0,

						ErrorClass: ErrorClass::Unknown,

						ErrorMessage: None,

						Service: service.to_string(),

						Success: true,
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

						DelayMs: Delay.as_millis() as u64,

						ErrorClass,

						ErrorMessage: Some(self.RedactSensitiveData(&E)),

						Service: service.to_string(),

						Success: false,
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
}

use std::{sync::Arc, time::Duration};

use crate::{
	Resilience::{
		BulkheadConfig::BulkheadConfiguration as BulkheadConfig,
		BulkheadExecutor::ResilienceBulkheadExecutor as BulkheadExecutor,
		BulkheadStatistics::ResilienceBulkheadStatistics as BulkheadStatistics,
		CircuitBreaker::ResilienceCircuitBreaker as CircuitBreaker,
		CircuitBreakerConfig::CircuitBreakerConfiguration as CircuitBreakerConfig,
		CircuitState::ResilienceCircuitState as CircuitState,
		CircuitStatistics::ResilienceCircuitStatistics as CircuitStatistics,
		ResilienceOrchestrator::ResilienceResilienceOrchestrator,
		Retry::{
			ErrorClass::RetryErrorClass as ErrorClass,
			RetryEvent::RetryRetryEvent as RetryEvent,
			RetryManager::RetryRetryManager as RetryManager,
			RetryPolicy::RetryRetryPolicy as RetryPolicy,
		},
		Timeout::ResilienceTimeout as TimeoutManager,
	},
	dev_log,
};
