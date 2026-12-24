use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Max::SearchMatch::Struct as SearchMatch;

/// One matching file with its matches and relevance score.
#[derive(Debug, Clone)]
pub struct Struct {
	/// File path
	pub path:String,

	/// File name
	pub file_name:String,

	/// Matched lines with context
	pub matches:Vec<SearchMatch>,

	/// Relevance score (higher = more relevant)
	pub relevance:f64,

	/// Matched language (if applicable)
	pub language:Option<String>,
}
