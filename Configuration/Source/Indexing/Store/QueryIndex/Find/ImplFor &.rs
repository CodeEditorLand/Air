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
			FileIndex::Struct as FileIndex,
			FileMetadata::Struct as FileMetadata,
		},
		Store::QueryIndex::Max::{
			PaginatedSearchResults::Struct as PaginatedSearchResults,
			SearchResult::Struct as SearchResult,
		},
	},
	Result,
	dev_log,
};
