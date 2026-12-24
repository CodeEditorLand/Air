impl Struct {
	/// Redact password/token/API-key/secret/Authorization/credit-card/SSN
	/// patterns in an error message.
	pub fn RedactSensitiveData(&self, message:&str) -> String {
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
