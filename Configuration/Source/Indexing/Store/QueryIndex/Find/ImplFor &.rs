//! # LibraryAir::Indexing::Store::QueryIndex::Find::ImplForRef: `IntoIterator` for `&PaginatedSearchResults`

impl<'a> IntoIterator for &'a PaginatedSearchResultsBody {
	type Item = &'a SearchResult;

	type IntoIter = std::slice::Iter<'a, SearchResult>;

	fn into_iter(self) -> Self::IntoIter { self.results.iter() }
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
				MaxPaginatedSearchResults as PaginatedSearchResultsBody,
				PaginatedSearchResultsRow as PaginatedSearchResults,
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
