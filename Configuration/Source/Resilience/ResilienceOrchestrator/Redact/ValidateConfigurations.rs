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
use crate::dev_log;
use crate::Resilience::BulkheadConfig::Struct as BulkheadConfig;
use crate::Resilience::BulkheadExecutor::Struct as BulkheadExecutor;
use crate::Resilience::BulkheadStatistics::Struct as BulkheadStatistics;
use crate::Resilience::CircuitBreaker::Struct as CircuitBreaker;
use crate::Resilience::CircuitBreakerConfig::Struct as CircuitBreakerConfig;
use crate::Resilience::CircuitState::Enum as CircuitState;
use crate::Resilience::CircuitStatistics::Struct as CircuitStatistics;
use crate::Resilience::Retry::ErrorClass::Enum as ErrorClass;
use crate::Resilience::Retry::RetryEvent::Struct as RetryEvent;
use crate::Resilience::Retry::RetryManager::Struct as RetryManager;
use crate::Resilience::Retry::RetryPolicy::Struct as RetryPolicy;
use crate::Resilience::Timeout::Struct as TimeoutManager;
use crate::Resilience::ResilienceOrchestrator::Struct;
