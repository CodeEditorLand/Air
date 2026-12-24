#[path = "PaginatedSearchResults/ImplIntoIterator.rs"]
pub mod ImplIntoIterator;

/// One page of ranked search results and the total count.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Current page of results
	pub results:Vec<SearchResult>,

	/// Total number of results (across all pages)
	pub total_count:u32,

	/// Current page number (0-indexed)
	pub page:u32,

	/// Number of pages
	pub total_pages:u32,

	/// Results per page
	pub page_size:u32,
}

use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Max::SearchResult::Struct as SearchResult;
