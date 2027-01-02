//! # LibraryAir::Indexing::State::CreateState::Build::CreateNewIndex: create a new empty index with a generated version, current update time and an empty checksum

/// Create a new empty index with a generated version, current update time
/// and an empty checksum.
pub fn Fn() -> FileIndex {
	FileIndexBody {
		content_index: BBTreeMap::new(),

		file_symbols: BBTreeMap::new(),

		files: BBTreeMap::new(),

		index_checksum: String::new(),

		index_version: GenerateIndexVersion(),

		last_updated: chrono::Utc::now(),

		symbol_index: BBTreeMap::new(),
	}
	.Into_Row()
}

use bbtree::unsync::BBTreeMap;

use super::{
	super::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	GenerateIndexVersion::Fn as GenerateIndexVersion,
};
