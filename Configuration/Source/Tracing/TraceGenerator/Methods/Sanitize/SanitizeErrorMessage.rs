//! # LibraryAir::Tracing::TraceGenerator::Methods::Sanitize::SanitizeErrorMessage: replace credential-like substrings in `<message>` with redaction markers

impl TracingTraceGenerator {
	/// Replace credential-like substrings in `<message>` with redaction
	/// markers.
	pub(crate) fn SanitizeErrorMessage(&self, message: &str) -> String {
		let mut sanitized = message.to_string();

		for (pattern, replacement) in Patterns.iter() {
			sanitized =
				pattern.replace_all(&sanitized, *replacement).to_string();
		}

		sanitized
	}
}

/// The static credential patterns compiled once per process.
static Patterns: LazyLock<Vec<(Arc<Regex>, &'static str)>> =
	LazyLock::new(|| {
		[
			(r"(?i)password[=:]\S+", "password=[REDACTED]"),
			(r"(?i)token[=:]\S+", "token=[REDACTED]"),
			(r"(?i)secret[=:]\S+", "secret=[REDACTED]"),
			(r"(?i)(api|private)[_-]?key[=:]\S+", "api_key=[REDACTED]"),
			(
				r"(?i)authorization[=[:space:]]+Bearer[[:space:]]+\S+",
				"Authorization: Bearer ***",
			),
		]
		.into_iter()
		.filter_map(|(pattern, replacement)| {
			Hosted::Regex::Cache::Fn(pattern)
				.ok()
				.map(|Each| (Each, replacement))
		})
		.collect()
	});

use std::sync::{Arc, LazyLock};

use regex::Regex;

use crate::Tracing::TraceGenerator::TracingTraceGenerator;
