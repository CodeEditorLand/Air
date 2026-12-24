/// The whole in-memory file index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Indexed files with complete metadata.
	pub files:HashMap<PathBuf, FileMetadata>,

	/// Content index for fast text search: maps words/tokens to file paths
	/// where they appear.
	pub content_index:HashMap<String, Vec<PathBuf>>,

	/// Symbol index for the outline view and go-to-symbol: maps symbol names
	/// to their definitions.
	pub symbol_index:HashMap<String, Vec<SymbolLocation>>,

	/// Reverse symbol index: symbols recorded per file.
	pub file_symbols:HashMap<PathBuf, Vec<SymbolInfo>>,

	/// Last update timestamp for all indexes.
	pub last_updated:chrono::DateTime<chrono::Utc>,

	/// Index version string.
	pub index_version:String,

	/// Index checksum for integrity verification.
	pub index_checksum:String,
}

use std::{
	collections::HashMap,
	path::PathBuf,
};

use serde::{Deserialize, Serialize};

use super::{
	FileMetadata::Struct as FileMetadata,
	SymbolInfo::Struct as SymbolInfo,
	SymbolLocation::Struct as SymbolLocation,
};
