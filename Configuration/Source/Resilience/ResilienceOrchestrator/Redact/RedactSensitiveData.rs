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
