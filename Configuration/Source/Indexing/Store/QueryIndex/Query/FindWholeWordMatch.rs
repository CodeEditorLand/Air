//! # LibraryAir::Indexing::Store::QueryIndex::Query::FindWholeWordMatch: find whole word match with word boundary detection

/// Find whole word match with word boundary detection
pub fn Fn(line: &str, word: &str) -> Option<usize> {
	let mut start = 0;

	while let Some(pos) = line[start..].find(word) {
		let actual_pos = start + pos;

		// Check word boundary before
		let valid_before = actual_pos == 0
			|| line
				.chars()
				.nth(actual_pos - 1)
				.map_or(true, |c| !c.is_alphanumeric() && c != '_');

		// Check word boundary after
		let match_end = actual_pos + word.len();

		if valid_before
			&& (match_end == line.len()
				|| line
					.chars()
					.nth(match_end)
					.map_or(true, |c| !c.is_alphanumeric() && c != '_'))
		{
			return Some(actual_pos);
		}

		start = actual_pos + 1;
	}

	None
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
