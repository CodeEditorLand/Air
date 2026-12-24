use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Max::SearchMatch::Struct as SearchMatch;

/// Calculate relevance score for search results
pub fn Fn(matches:&[SearchMatch], metadata:&FileMetadata) -> f64 {
	let match_count = matches.len();

	// Base relevance: ratio of matching lines to total lines
	let mut relevance =
		(match_count as f64 / (metadata.line_count.unwrap_or(1) as f64)) * 10.0;

	// Bonus for more matches
	if match_count > 0 {
		relevance += (match_count as f64).log10() * 0.5;
	}

	// Bonus for recently modified files
	let days_old = (chrono::Utc::now() - metadata.modified).num_days() as f64;

	relevance += 1.0 / (days_old + 1.0).max(1.0);

	relevance.min(10.0).max(0.0)
}
