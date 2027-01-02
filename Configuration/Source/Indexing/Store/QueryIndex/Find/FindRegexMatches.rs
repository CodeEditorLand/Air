//! # LibraryAir::Indexing::Store::QueryIndex::Find::FindRegexMatches: find regex matches in content

/// Find regex matches in content
pub fn Fn(content: &str, regex: &Regex) -> Vec<SearchMatch> {
	let mut matches = Vec::new();

	let lines: Vec<&str> = content.lines().collect();

	for (line_idx, line) in lines.iter().enumerate() {
		let line_number = line_idx as u32 + 1;

		for mat in regex.find_iter(line) {
			matches.push(
				SearchMatchBody {
					context_after: Vec::new(),
					context_before: Vec::new(),
					line_content: line.to_string(),
					line_number,
					match_end: mat.end(),
					match_start: mat.start(),
				}
				.Into_Row(),
			);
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
		Store::QueryIndex::Max::SearchMatch::{
			MaxSearchMatch as SearchMatchBody,
			SearchMatchRow as SearchMatch,
		},
	},
	Result,
	dev_log,
};
