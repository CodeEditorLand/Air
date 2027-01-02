//! # LibraryAir::Indexing::Store::QueryIndex::Max::SearchMatch: one match inside a file line with surrounding context

/// One match inside a file line with surrounding context.
#[derive(Debug, Clone)]
pub struct MaxSearchMatch {
	/// Line number (1-indexed)
	pub line_number: u32,

	/// Line content
	pub line_content: String,

	/// Match start position
	pub match_start: usize,

	/// Match end position
	pub match_end: usize,

	/// Lines before match for context
	pub context_before: Vec<String>,

	/// Lines after match for context
	pub context_after: Vec<String>,
}

/// Validates one search match row body.
fn Validate_SearchMatch(Body: &MaxSearchMatch) -> Result<(), String> {
	if Body.line_number == 0 {
		return Err(String::from(
			"AirIndexingSearchMatch needs a 1-based line_number",
		));
	}

	Ok(())
}

// Kind subject for one search match row.
Common::Define_Notice_Kind!(
	SearchMatchKind,
	"AirIndexingSearchMatch",
	MaxSearchMatch,
	Columns = [
		"line_number",
		"line_content",
		"match_start",
		"match_end",
		"context_before",
		"context_after"
	],
	Validate = Validate_SearchMatch
);

/// Canonical Container row for one search match record.
pub type SearchMatchRow = Common::Notice::Container<SearchMatchKind>;

impl MaxSearchMatch {
	/// Stable NoticeID for one search match row: line number and match start.
	pub fn Notice_ID(&self) -> String {
		format!(
			"AirIndexingSearchMatch:{}:{}",
			self.line_number, self.match_start
		)
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> SearchMatchRow {
		SearchMatchRow::From_Body(self.Notice_ID(), self)
	}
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
	dev_log,
};
