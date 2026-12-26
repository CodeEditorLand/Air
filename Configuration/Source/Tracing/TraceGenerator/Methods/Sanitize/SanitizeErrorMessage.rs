impl Struct {

	/// Replace credential-like substrings in `<message>` with redaction
	/// markers.
	pub(crate) fn SanitizeErrorMessage(&self, message:&str) -> String {
		let mut sanitized = message.to_string();

		let patterns:Vec<(&str, &str)> = vec![
			(r"(?i)password[=:]\S+", "password=[REDACTED]"),

			(r"(?i)token[=:]\S+", "token=[REDACTED]"),

			(r"(?i)secret[=:]\S+", "secret=[REDACTED]"),

			(r"(?i)(api|private)[_-]?key[=:]\S+", "api_key=[REDACTED]"),

			(
				r"(?i)authorization[=[:space:]]+Bearer[[:space:]]+\S+",

				"Authorization: Bearer ***",
			),
		];

		for (pattern, replacement) in patterns {
			match regex::Regex::new(pattern) {
				Ok(re) => {
					sanitized =
						re.replace_all(&sanitized, replacement).to_string();
				},

				Err(_) => {},
			}
		}

		sanitized
	}
}

use crate::Tracing::TraceGenerator::Struct;
