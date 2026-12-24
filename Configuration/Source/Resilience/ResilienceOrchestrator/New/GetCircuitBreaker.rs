impl Struct {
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
