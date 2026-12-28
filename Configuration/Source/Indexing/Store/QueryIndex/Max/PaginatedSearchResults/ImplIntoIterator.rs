impl IntoIterator for Struct {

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
			FileIndex::Struct as FileIndex,
			FileMetadata::Struct as FileMetadata,
		},
		Store::QueryIndex::Max::{
			PaginatedSearchResults::{
				Struct as PaginatedSearchResults,
				Struct,
			},
			SearchResult::Struct as SearchResult,
		},
	},
	Result,
	dev_log,
};
