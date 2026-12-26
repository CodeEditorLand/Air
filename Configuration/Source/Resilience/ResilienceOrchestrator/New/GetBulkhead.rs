impl Struct {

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
