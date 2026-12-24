/// Delegate to `CreateState::Build::CreateNewIndex::Fn`.
pub fn Fn() -> FileIndex {
	use crate::Indexing::State::CreateState::Build::CreateNewIndex::Fn as StateCreateNewIndex;

	StateCreateNewIndex()
}

use std::path::{Path, PathBuf};
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
