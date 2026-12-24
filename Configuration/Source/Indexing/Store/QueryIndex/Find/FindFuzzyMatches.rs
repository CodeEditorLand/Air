/// Find the query substring on each line and keep it when its Levenshtein
/// distance to the query is within `max_distance`.
pub fn Fn(
	content:&str,

	query:&str,

	case_sensitive:bool,

	max_distance:usize,
) -> Vec<SearchMatch> {
	let mut matches = Vec::new();

	let lines:Vec<&str> = content.lines().collect();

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
					matches.push(SearchMatch {
						context_after:Vec::new(),
						context_before:Vec::new(),
						line_content:line.to_string(),
						line_number:line_idx as u32 + 1,
						match_end:pos + query.len(),
						match_start:pos,
					});
				}
			},

			None => {},
		}
	}

	matches
}

use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Find::CalculateLevenshteinDistance::Fn as CalculateLevenshteinDistance;
use crate::Indexing::Store::QueryIndex::Max::SearchMatch::Struct as SearchMatch;
