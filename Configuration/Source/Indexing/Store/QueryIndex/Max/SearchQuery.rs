use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Max::SearchMode::Enum as SearchMode;

/// One search request: text, mode, matching options and pagination.
#[derive(Debug, Clone)]
pub struct Struct {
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
