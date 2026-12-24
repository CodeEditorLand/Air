use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Max::SearchResult::Struct as SearchResult;
use crate::Indexing::Store::QueryIndex::Max::PaginatedSearchResults::Struct as PaginatedSearchResults;
use crate::Indexing::Store::QueryIndex::Max::PaginatedSearchResults::Struct;

impl IntoIterator for Struct {
	type Item = SearchResult;

	type IntoIter = std::vec::IntoIter<SearchResult>;

	fn into_iter(self) -> Self::IntoIter { self.results.into_iter() }
}
