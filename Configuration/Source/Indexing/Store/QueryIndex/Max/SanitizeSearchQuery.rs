//! # LibraryAir::Indexing::Store::QueryIndex::Max::SanitizeSearchQuery: remove NUL and control characters from `query`

/// Remove NUL and control characters from `query`.
///
/// # Errors
///
/// Returns `AirError::Validation` when the sanitized query is longer than
/// 1000 bytes.
pub fn Fn(query: &str) -> Result<String> {
	// Remove null bytes and control characters
	let sanitized: String =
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

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
	},
	Result,
	dev_log,
};
