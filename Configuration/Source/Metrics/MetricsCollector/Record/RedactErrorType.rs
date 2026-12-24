impl Struct {
	/// Lowercase `ErrorType`; return `sensitive_error` when it contains
	/// `password`, `token` or `secret`.
	pub(in crate::Metrics::MetricsCollector) fn RedactErrorType(&self, ErrorType:&str) -> String {
		let Redacted = ErrorType.to_lowercase();

		// Redact common patterns
		if Redacted.contains("password")
			|| Redacted.contains("token")
			|| Redacted.contains("secret")
		{
			return "sensitive_error".to_string();
		}

		Redacted
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicI64, AtomicU64, Ordering},
};
use crate::AirError;
use crate::Metrics::AggregationValidator::Struct as AggregationValidator;
use crate::Metrics::MinMaxUpdate::MinMaxUpdate;
use crate::Result;
use crate::dev_log;
use crate::Metrics::MetricsCollector::Struct;
