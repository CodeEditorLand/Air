/// Create a new empty index with a generated version, current update time
/// and an empty checksum.
pub fn Fn() -> FileIndex {
	FileIndex {
		content_index:BBTreeMap::new(),

		file_symbols:BBTreeMap::new(),

		files:BBTreeMap::new(),

		index_checksum:String::new(),

		index_version:GenerateIndexVersion(),

		last_updated:chrono::Utc::now(),

		symbol_index:BBTreeMap::new(),
	}
}

use bbtree::unsync::BBTreeMap;

use super::{
	super::Contract::FileIndex::ContractFileIndex as FileIndex,
	GenerateIndexVersion::Fn as GenerateIndexVersion,
};
