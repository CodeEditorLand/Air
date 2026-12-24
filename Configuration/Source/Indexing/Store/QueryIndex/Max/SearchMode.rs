use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;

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
