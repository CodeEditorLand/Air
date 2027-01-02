//! # LibraryAir::Indexing::Store::QueryIndex::Find::CalculateRelevance: calculate relevance score for search results

/// Calculate relevance score for search results
pub fn Fn(matches: &[SearchMatch], metadata: &FileMetadata) -> f64 {
	let match_count = matches.len();

	// Base relevance: ratio of matching lines to total lines
	let mut relevance = (match_count as f64
		/ (metadata.Body.line_count.unwrap_or(1) as f64))
		* 10.0;

	// Bonus for more matches
	if match_count > 0 {
		relevance += (match_count as f64).log10() * 0.5;
	}

	// Bonus for recently modified files
	let days_old =
		(chrono::Utc::now() - metadata.Body.modified).num_days() as f64;

	relevance += 1.0 / (days_old + 1.0).max(1.0);

	relevance.min(10.0).max(0.0)
}

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::{
		State::CreateState::Contract::{
			FileIndex::{
				ContractFileIndex as FileIndexBody,
				FileIndexRow as FileIndex,
			},
			FileMetadata::{
				ContractFileMetadata as FileMetadataBody,
				FileMetadataRow as FileMetadata,
			},
		},
		Store::QueryIndex::Max::SearchMatch::{
			MaxSearchMatch as SearchMatchBody,
			SearchMatchRow as SearchMatch,
		},
	},
	Result,
	dev_log,
};
