//! # LibraryAir::Indexing::Store::QueryIndex::Max::SearchResult: one matching file with its matches and relevance score

/// One matching file with its matches and relevance score.
#[derive(Debug, Clone)]
pub struct MaxSearchResult {
	/// File path
	pub path: String,

	/// File name
	pub file_name: String,

	/// Matched lines with context
	pub matches: Vec<SearchMatch>,

	/// Relevance score (higher = more relevant)
	pub relevance: f64,

	/// Matched language (if applicable)
	pub language: Option<String>,
}

/// Validates one search result row body.
fn Validate_SearchResult(Body: &MaxSearchResult) -> Result<(), String> {
	if Body.path.trim().is_empty() {
		return Err(String::from(
			"AirIndexingSearchResult needs a non-empty path",
		));
	}

	for Match in &Body.matches {
		Match.Validate()?;
	}

	Ok(())
}

// Kind subject for one search result row.
Common::Define_Notice_Kind!(
	SearchResultKind,
	"AirIndexingSearchResult",
	MaxSearchResult,
	Columns = ["path", "file_name", "matches", "relevance", "language"],
	Validate = Validate_SearchResult
);

/// Canonical Container row for one matching file result.
pub type SearchResultRow = Common::Notice::Container<SearchResultKind>;

impl MaxSearchResult {
	/// Stable NoticeID for one search result row: its file path.
	pub fn Notice_ID(&self) -> String {
		format!("AirIndexingSearchResult:{}", self.path)
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> SearchResultRow {
		SearchResultRow::From_Body(self.Notice_ID(), self)
	}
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
	dev_log,
};
