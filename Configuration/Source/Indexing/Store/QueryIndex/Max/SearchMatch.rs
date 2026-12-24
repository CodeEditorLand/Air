/// One match inside a file line with surrounding context.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Line number (1-indexed)
	pub line_number:u32,

	/// Line content
	pub line_content:String,

	/// Match start position
	pub match_start:usize,

	/// Match end position
	pub match_end:usize,

	/// Lines before match for context
	pub context_before:Vec<String>,

	/// Lines after match for context
	pub context_after:Vec<String>,
}

use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
