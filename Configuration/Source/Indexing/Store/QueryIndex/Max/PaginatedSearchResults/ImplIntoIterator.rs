impl IntoIterator for MaxPaginatedSearchResults {
	type Item = SearchResult;

	type IntoIter = std::vec::IntoIter<SearchResult>;

	fn into_iter(self) -> Self::IntoIter { self.results.into_iter() }
}

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::{
		State::CreateState::Contract::{
			FileIndex::ContractFileIndex as FileIndex,
			FileMetadata::ContractFileMetadata as FileMetadata,
		},
		Store::QueryIndex::Max::{
			PaginatedSearchResults::{
				MaxPaginatedSearchResults as PaginatedSearchResults,
				MaxPaginatedSearchResults,
			},
			SearchResult::MaxSearchResult as SearchResult,
		},
	},
	Result,
	dev_log,
};
