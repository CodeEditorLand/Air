use std::collections::HashMap;

use super::super::Contract::FileIndex::Struct as FileIndex;
use super::GenerateIndexVersion::Fn as GenerateIndexVersion;

/// Create a new empty index with a generated version, current update time
/// and an empty checksum.
pub fn Fn() -> FileIndex {
	FileIndex {
		content_index:HashMap::new(),

		file_symbols:HashMap::new(),

		files:HashMap::new(),

		index_checksum:String::new(),

		index_version:GenerateIndexVersion(),

		last_updated:chrono::Utc::now(),

		symbol_index:HashMap::new(),
	}
}
