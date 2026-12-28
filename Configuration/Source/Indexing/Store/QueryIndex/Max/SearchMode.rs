/// How the query text is matched against files.
#[derive(Debug, Clone, PartialEq)]
pub enum Enum {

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
		FileIndex::Struct as FileIndex,
		FileMetadata::Struct as FileMetadata,
	},
	Result,
	dev_log,
};
