use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;

/// Remove NUL and control characters from `query`.
///
/// # Errors
///
/// Returns `AirError::Validation` when the sanitized query is longer than
/// 1000 bytes.
pub fn Fn(query:&str) -> Result<String> {
	// Remove null bytes and control characters
	let sanitized:String =
		query.chars().filter(|c| *c != '\0' && !c.is_control()).collect();

	// Limit query length
	if sanitized.len() > 1000 {
		return Err(AirError::Validation(
			"Search query exceeds maximum length of 1000 characters"
				.to_string(),
		));
	}

	Ok(sanitized)
}
