/// Default number of search results per page when `max_results` is 0.
pub const Const:u32 = 100;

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
