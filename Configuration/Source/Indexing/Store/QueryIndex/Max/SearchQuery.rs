/// One search request: text, mode, matching options and pagination.
#[derive(Debug, Clone)]
pub struct MaxSearchQuery {
	/// Search text
	pub query:String,

	/// Query mode (regex, literal, fuzzy)
	pub mode:SearchMode,

	/// Case sensitive search
	pub case_sensitive:bool,

	/// Exact word match
	pub whole_word:bool,

	/// Regex pattern (only for regex mode)
	pub regex:Option<Regex>,

	/// Maximum results per page
	pub max_results:u32,

	/// Page number for pagination
	pub page:u32,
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
		Store::QueryIndex::Max::SearchMode::MaxSearchMode as SearchMode,
	},
	Result,
	dev_log,
};
