impl Struct {

	/// Redact labelled credentials and bearer tokens in an error message.
	///
	/// Covers URL userinfo (`scheme://user:pass@host`),
	/// `password`/`passwd`/`pwd`, `token`,
	/// `api_key`/`private_key`/`secret_key`, `secret`, `Authorization: Bearer`,
	/// bare `Bearer` tokens, `credit_card` and `ssn`, including quoted and
	/// whitespace-separated `key: value` / `key=value` forms.
	pub fn RedactSensitiveData(&self, message:&str) -> String {
		let mut redacted = message.to_string();

		for (pattern, replacement) in Patterns.iter() {
			redacted = pattern.replace_all(&redacted, *replacement).to_string();
		}

		redacted
	}
}

/// Redaction patterns compiled once on first use; every pattern is static and
/// known to compile.
static Patterns:LazyLock<Vec<(Arc<Regex>, &'static str)>> = LazyLock::new(
	|| {
		[
		(
			r"(?i)([a-z][a-z0-9+.-]*://)[^/\s:@]+:[^/\s@]+@",

			"${1}[REDACTED]@",
		),
		(
			r#"(?i)(?:password|passwd|pwd)["']?\s*[=:]\s*["']?[^\s"',;&]+"#,

			"password=[REDACTED]",
		),
		(
			r#"(?i)(?:access[_-]?|refresh[_-]?|auth[_-]?)?token["']?\s*[=:]\s*["']?[^\s"',;&]+"#,

			"token=[REDACTED]",
		),
		(
			r#"(?i)(?:api|private|secret)[_-]?key["']?\s*[=:]\s*["']?[^\s"',;&]+"#,

			"api_key=[REDACTED]",
		),
		(
			r#"(?i)(?:client[_-]?)?secret["']?\s*[=:]\s*["']?[^\s"',;&]+"#,

			"secret=[REDACTED]",
		),
		(
			r#"(?i)authorization["']?\s*[=:]\s*["']?\s*Bearer\s+\S+"#,

			"Authorization: Bearer [REDACTED]",
		),
		(
			r"(?i)\bBearer\s+[A-Za-z0-9._~+/=-]+",

			"Bearer [REDACTED]",
		),
		(
			r#"(?i)credit[_-]?card["']?\s*[=:]\s*["']?\d[\d -]{10,18}\d"#,

			"credit_card=[REDACTED]",
		),
		(
			r#"(?i)ssn["']?\s*[=:]\s*["']?[\d-]{9,11}"#,

			"ssn=[REDACTED]",
		),
	]
	.into_iter()
	.filter_map(|(pattern, replacement)| {
		Hosted::Regex::Cache::Fn(pattern)
			.ok()
			.map(|Each| (Each, replacement))
	})
	.collect()
	},
);

use std::{
	sync::{Arc, LazyLock},
	time::Duration,
};

use regex::Regex;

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
