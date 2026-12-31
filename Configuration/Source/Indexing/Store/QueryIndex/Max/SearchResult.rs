/// One matching file with its matches and relevance score.
#[derive(Debug, Clone)]
pub struct MaxSearchResult {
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

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::{
		State::CreateState::Contract::{
			FileIndex::ContractFileIndex as FileIndex,
			FileMetadata::ContractFileMetadata as FileMetadata,
		},
		Store::QueryIndex::Max::SearchMatch::MaxSearchMatch as SearchMatch,
	},
	Result,
	dev_log,
};
