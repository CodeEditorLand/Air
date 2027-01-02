//! # LibraryAir::Indexing::Store::QueryIndex::Find::FindFuzzyMatches: find the query substring on each line and keep it when its Levenshtein distance to the query is within `max_distance`

/// Find the query substring on each line and keep it when its Levenshtein
/// distance to the query is within `max_distance`.
pub fn Fn(
	content: &str,

	query: &str,

	case_sensitive: bool,

	max_distance: usize,
) -> Vec<SearchMatch> {
	let mut matches = Vec::new();

	let lines: Vec<&str> = content.lines().collect();

	for (line_idx, line) in lines.iter().enumerate() {
		let line_to_search =
			if case_sensitive { line.to_string() } else { line.to_lowercase() };

		// Calculate Levenshtein distance for fuzzy matching
		match line_to_search.find(query) {
			Some(pos) => {
				// Check if the match is within the MaxDistance threshold
				let distance = CalculateLevenshteinDistance(
					&line_to_search[pos..pos.saturating_add(query.len())],
					query,
				);

				if distance <= max_distance {
					matches.push(
						SearchMatchBody {
							context_after: Vec::new(),
							context_before: Vec::new(),
							line_content: line.to_string(),
							line_number: line_idx as u32 + 1,
							match_end: pos + query.len(),
							match_start: pos,
						}
						.Into_Row(),
					);
				}
			},

			None => {},
		}
	}

	matches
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
		Store::QueryIndex::{
			Find::CalculateLevenshteinDistance::Fn as CalculateLevenshteinDistance,
			Max::SearchMatch::{
				MaxSearchMatch as SearchMatchBody,
				SearchMatchRow as SearchMatch,
			},
		},
	},
	Result,
	dev_log,
};
