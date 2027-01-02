//! # LibraryAir::Resilience::ResilienceOrchestrator::Redact::ValidateConfigurations: validate the supplied retry policy, the orchestrator's own retry policy, the circuit config, the bulkhead config and the bulkhead timeout

impl ResilienceResilienceOrchestrator {
	/// Validate the supplied retry policy, the orchestrator's own retry
	/// policy, the circuit config, the bulkhead config and the bulkhead
	/// timeout.
	///
	/// # Errors
	///
	/// Returns the first validation error as a message.
	pub fn ValidateConfigurations(
		&self,

		RetryPolicy: &RetryPolicy,

		CircuitConfig: &CircuitBreakerConfig,

		BulkheadConfig: &BulkheadConfig,
	) -> Result<(), String> {
		RetryManager::new(RetryPolicy.clone()).ValidatePolicy()?;

		self.retry_manager.ValidatePolicy()?;

		CircuitBreaker::ValidateConfig(CircuitConfig)?;

		BulkheadExecutor::ValidateConfig(BulkheadConfig)?;

		TimeoutManager::ValidateTimeout(Duration::from_secs(
			BulkheadConfig.timeout_secs,
		))?;

		Ok(())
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
