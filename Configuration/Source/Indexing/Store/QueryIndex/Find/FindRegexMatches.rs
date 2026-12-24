/// Find regex matches in content
pub fn Fn(content:&str, regex:&Regex) -> Vec<SearchMatch> {
	let mut matches = Vec::new();

	let lines:Vec<&str> = content.lines().collect();

	for (line_idx, line) in lines.iter().enumerate() {
		let line_number = line_idx as u32 + 1;

		for mat in regex.find_iter(line) {
			matches.push(SearchMatch {
				context_after:Vec::new(),
				context_before:Vec::new(),
				line_content:line.to_string(),
				line_number,
				match_end:mat.end(),
				match_start:mat.start(),
			});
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
use crate::Indexing::Store::QueryIndex::Max::SearchMatch::Struct as SearchMatch;
