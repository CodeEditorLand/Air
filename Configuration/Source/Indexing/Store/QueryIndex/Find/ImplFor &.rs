impl<'a> IntoIterator for &'a PaginatedSearchResults {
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
			FileIndex::ContractFileIndex as FileIndex,
			FileMetadata::ContractFileMetadata as FileMetadata,
		},
		Store::QueryIndex::Max::{
			PaginatedSearchResults::MaxPaginatedSearchResults as PaginatedSearchResults,
			SearchResult::MaxSearchResult as SearchResult,
		},
	},
	Result,
	dev_log,
};
