//! # LibraryAir::Resilience::Retry::RetryManager::ClassifyError: return the first `ErrorClassification` entry whose key (with `_` as a space) is a case-insensitive substring of `ErrorMessage`, or `Unknown` when none matches

impl RetryRetryManager {
	/// Return the first `ErrorClassification` entry whose key (with `_` as a
	/// space) is a case-insensitive substring of `ErrorMessage`, or `Unknown`
	/// when none matches.
	pub fn ClassifyError(&self, ErrorMessage: &str) -> ErrorClass {
		// Normalize separators so human-readable messages ("rate limit
		// exceeded") and identifier-style keys ("rate_limit_exceeded") match
		// the same classification pattern.
		let Lower = ErrorMessage.to_lowercase().replace('_', " ");

		for (pattern, class) in &self.Policy.ErrorClassification {
			if Lower.contains(&pattern.to_lowercase().replace('_', " ")) {
				return *class;
			}
		}

		ErrorClass::Unknown
	}
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::{
		ErrorClass::RetryErrorClass as ErrorClass,
		RetryManager::RetryRetryManager,
	},
	dev_log,
};
