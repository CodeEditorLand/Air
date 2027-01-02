//! # LibraryAir::Indexing::Store::QueryIndex::Max::PaginatedSearchResults: one page of ranked search results and the total count

#[path = "PaginatedSearchResults/ImplIntoIterator.rs"]
pub mod ImplIntoIterator;

/// One page of ranked search results and the total count.
#[derive(Debug, Clone)]
pub struct MaxPaginatedSearchResults {
	/// Current page of results
	pub results: Vec<SearchResult>,

	/// Total number of results (across all pages)
	pub total_count: u32,

	/// Current page number (0-indexed)
	pub page: u32,

	/// Number of pages
	pub total_pages: u32,

	/// Results per page
	pub page_size: u32,
}

/// Validates one paginated search result row body.
fn Validate_PaginatedSearchResults(
	Body: &MaxPaginatedSearchResults,
) -> Result<(), String> {
	if Body.page > Body.total_pages {
		return Err(String::from(
			"AirIndexingPaginatedSearchResults page is past total_pages",
		));
	}

	for Result in &Body.results {
		Result.Validate()?;
	}

	Ok(())
}

// Kind subject for one paginated search result row.
Common::Define_Notice_Kind!(
	PaginatedSearchResultsKind,
	"AirIndexingPaginatedSearchResults",
	MaxPaginatedSearchResults,
	Columns = ["results", "total_count", "page", "total_pages", "page_size"],
	Validate = Validate_PaginatedSearchResults
);

/// Canonical Container row for one page of search results.
pub type PaginatedSearchResultsRow =
	Common::Notice::Container<PaginatedSearchResultsKind>;

impl MaxPaginatedSearchResults {
	/// Stable NoticeID for one paginated search result row: its page.
	pub fn Notice_ID(&self) -> String {
		format!("AirIndexingPaginatedSearchResults:{}", self.page)
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> PaginatedSearchResultsRow {
		PaginatedSearchResultsRow::From_Body(self.Notice_ID(), self)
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
		Store::QueryIndex::Max::SearchResult::{
			MaxSearchResult as SearchResultBody,
			SearchResultRow as SearchResult,
		},
	},
	dev_log,
};
