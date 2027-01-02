//! # LibraryAir::Tracing::TraceGenerator::Methods::Sanitize::SanitizeAttributes: replace attribute values whose keys contain a sensitive term with `[REDACTED]`

impl TracingTraceGenerator {
	/// Replace attribute values whose keys contain a sensitive term with
	/// `[REDACTED]`.
	pub(crate) fn SanitizeAttributes(
		&self,

		mut attributes: BBTreeMap<String, String>,
	) -> BBTreeMap<String, String> {
		let sensitive_keys = vec![
			"password",
			"token",
			"secret",
			"api_key",
			"authorization",
			"credential",
			"auth",
			"private_key",
			"session_token",
		];

		// Collect keys first to avoid borrowing issues
		let attr_keys: Vec<String> = attributes.keys().cloned().collect();

		for key in sensitive_keys {
			let key_lower = key.to_lowercase();

			for attr_key in &attr_keys {
				if attr_key.to_lowercase().contains(&key_lower) {
					attributes
						.insert(attr_key.clone(), "[REDACTED]".to_string());
				}
			}
		}

		attributes
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Tracing::TraceGenerator::TracingTraceGenerator;
