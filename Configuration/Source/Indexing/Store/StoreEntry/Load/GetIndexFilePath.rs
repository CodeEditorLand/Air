/// Return `index_directory/file_index.json`.
pub fn Fn(index_directory:&Path) -> PathBuf {
	index_directory.join("file_index.json")
}

use std::path::{Path, PathBuf};
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
