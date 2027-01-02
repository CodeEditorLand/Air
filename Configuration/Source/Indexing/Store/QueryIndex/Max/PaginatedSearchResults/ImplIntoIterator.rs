//! # LibraryAir::Indexing::Store::QueryIndex::Max::PaginatedSearchResults::ImplIntoIterator: `IntoIterator` for `PaginatedSearchResults`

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
			FileIndex::{
				ContractFileIndex as FileIndexBody,
				FileIndexRow as FileIndex,
			},
			FileMetadata::{
				ContractFileMetadata as FileMetadataBody,
				FileMetadataRow as FileMetadata,
			},
		},
		Store::QueryIndex::Max::{
			PaginatedSearchResults::{
				MaxPaginatedSearchResults as PaginatedSearchResults,
				MaxPaginatedSearchResults,
			},
			SearchResult::{
				MaxSearchResult as SearchResultBody,
				SearchResultRow as SearchResult,
			},
		},
	},
	Result,
	dev_log,
};
