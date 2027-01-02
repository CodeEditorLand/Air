//! # LibraryAir::Indexing::Store::QueryIndex::Max::SearchMode: how the query text is matched against files

/// How the query text is matched against files.
#[derive(Debug, Clone, PartialEq)]
pub enum MaxSearchMode {
	/// Literal text search
	Literal,

	/// Regular expression search
	Regex,

	/// Fuzzy search with typo tolerance
	Fuzzy,

	/// Exact match
	Exact,
}

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
	},
	Result,
	dev_log,
};
