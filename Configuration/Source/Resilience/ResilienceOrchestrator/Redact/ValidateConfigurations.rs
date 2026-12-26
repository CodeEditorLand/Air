impl Struct {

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

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::{
	Resilience::{
		BulkheadConfig::Struct as BulkheadConfig,
		BulkheadExecutor::Struct as BulkheadExecutor,
		BulkheadStatistics::Struct as BulkheadStatistics,
		CircuitBreaker::Struct as CircuitBreaker,
		CircuitBreakerConfig::Struct as CircuitBreakerConfig,
		CircuitState::Enum as CircuitState,
		CircuitStatistics::Struct as CircuitStatistics,
		ResilienceOrchestrator::Struct,
		Retry::{
			ErrorClass::Enum as ErrorClass,
			RetryEvent::Struct as RetryEvent,
			RetryManager::Struct as RetryManager,
			RetryPolicy::Struct as RetryPolicy,
		},
		Timeout::Struct as TimeoutManager,
	},
	dev_log,
};
