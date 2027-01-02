//! # LibraryAir::Indexing::Store::QueryIndex::Query::FindMatchesWithContext: find matches in content with surrounding context

/// Find matches in content with surrounding context
pub fn Fn(
	content: &str,

	query: &str,

	case_sensitive: bool,

	whole_word: bool,
) -> Vec<SearchMatch> {
	let mut matches = Vec::new();

	let lines: Vec<&str> = content.lines().collect();

	let search_in = |line: &str| -> Option<(usize, usize)> {
		let line_to_search =
			if case_sensitive { line.to_string() } else { line.to_lowercase() };

		let query_to_find = if case_sensitive {
			query.to_string()
		} else {
			query.to_lowercase()
		};

		(if whole_word {
			FindWholeWordMatch(&line_to_search, &query_to_find)
		} else {
			line_to_search.find(&query_to_find)
		})
		.map(|s| (s, s + query.len()))
	};

	for (line_idx, line) in lines.iter().enumerate() {
		match search_in(line) {
			Some((match_start, match_end)) => {
				// Get context lines (2 before, 2 after)
				let context_start = line_idx.saturating_sub(2);

				let context_end = (line_idx + 3).min(lines.len());

				let context_before = lines[context_start..line_idx]
					.iter()
					.map(|s| s.to_string())
					.collect();

				matches.push(
					SearchMatchBody {
						context_after: lines[line_idx + 1..context_end]
							.iter()
							.map(|s| s.to_string())
							.collect(),
						context_before,
						line_content: line.to_string(),
						line_number: line_idx as u32 + 1,
						match_end,
						match_start,
					}
					.Into_Row(),
				);
			},

			_ => {},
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
			Max::SearchMatch::{
				MaxSearchMatch as SearchMatchBody,
				SearchMatchRow as SearchMatch,
			},
			Query::FindWholeWordMatch::Fn as FindWholeWordMatch,
		},
	},
	Result,
	dev_log,
};
