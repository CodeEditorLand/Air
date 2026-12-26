/// Find exact matches (word boundary and case-sensitive)
pub fn Fn(content:&str, query:&str) -> Vec<SearchMatch> {

	FindMatchesWithContext(content, query, true, true)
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
		Store::QueryIndex::{
			Max::SearchMatch::Struct as SearchMatch,
			Query::FindMatchesWithContext::Fn as FindMatchesWithContext,
		},
	},
	Result,
	dev_log,
};
