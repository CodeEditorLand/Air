//! # LibraryAir::Indexing::Store::QueryIndex::Max::SearchQuery: one search request: text, mode, matching options and pagination

/// One search request: text, mode, matching options and pagination.
#[derive(Debug, Clone)]
pub struct MaxSearchQuery {
	/// Search text
	pub query: String,

	/// Query mode (regex, literal, fuzzy)
	pub mode: SearchMode,

	/// Case sensitive search
	pub case_sensitive: bool,

	/// Exact word match
	pub whole_word: bool,

	/// Regex pattern (only for regex mode)
	pub regex: Option<Regex>,

	/// Maximum results per page
	pub max_results: u32,

	/// Page number for pagination
	pub page: u32,
}

/// Validates one search query row body.
fn Validate_SearchQuery(_Body: &MaxSearchQuery) -> Result<(), String> { Ok(()) }

// Kind subject for one search query row.
Common::Define_Notice_Kind!(
	SearchQueryKind,
	"AirIndexingSearchQuery",
	MaxSearchQuery,
	Columns = [
		"query",
		"mode",
		"case_sensitive",
		"whole_word",
		"regex",
		"max_results",
		"page"
	],
	Validate = Validate_SearchQuery
);

/// Canonical Container row for one search query request.
pub type SearchQueryRow = Common::Notice::Container<SearchQueryKind>;

impl MaxSearchQuery {
	/// Stable NoticeID for one search query row: query text and page.
	pub fn Notice_ID(&self) -> String {
		format!("AirIndexingSearchQuery:{}:{}", self.query, self.page)
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> SearchQueryRow {
		SearchQueryRow::From_Body(self.Notice_ID(), self)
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
		Store::QueryIndex::Max::SearchMode::MaxSearchMode as SearchMode,
	},
	dev_log,
};
