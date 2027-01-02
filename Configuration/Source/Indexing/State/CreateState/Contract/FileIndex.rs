//! # LibraryAir::Indexing::State::CreateState::Contract::FileIndex: the whole in-memory file index

/// The whole in-memory file index.
#[derive(Debug, Clone)]
pub struct ContractFileIndex {
	/// Indexed files with complete metadata.
	pub files: BBTreeMap<PathBuf, FileMetadata>,

	/// Content index for fast text search: maps words/tokens to file paths
	/// where they appear.
	pub content_index: BBTreeMap<String, Vec<PathBuf>>,

	/// Symbol index for the outline view and go-to-symbol: maps symbol names
	/// to their definitions.
	pub symbol_index: BBTreeMap<String, Vec<SymbolLocation>>,

	/// Reverse symbol index: symbols recorded per file.
	pub file_symbols: BBTreeMap<PathBuf, Vec<SymbolInfo>>,

	/// Last update timestamp for all indexes.
	pub last_updated: chrono::DateTime<chrono::Utc>,

	/// Index version string.
	pub index_version: String,

	/// Index checksum for integrity verification.
	pub index_checksum: String,
}

/// Validates one in-memory file index row body.
fn Validate_FileIndex(Body: &ContractFileIndex) -> Result<(), String> {
	if Body.index_version.trim().is_empty() {
		return Err(String::from(
			"AirIndexingFileIndex needs a non-empty index_version",
		));
	}

	for Metadata in Body.files.values() {
		Metadata.Validate()?;
	}

	for Location in Body.symbol_index.values().flatten() {
		Location.Validate()?;
	}

	for Symbol in Body.file_symbols.values().flatten() {
		Symbol.Validate()?;
	}

	Ok(())
}

// Kind subject for one in-memory file index row.
Common::Define_Notice_Kind!(
	FileIndexKind,
	"AirIndexingFileIndex",
	ContractFileIndex,
	Columns = [
		"files",
		"content_index",
		"symbol_index",
		"file_symbols",
		"last_updated",
		"index_version",
		"index_checksum"
	],
	Validate = Validate_FileIndex
);

/// Canonical Container row for one in-memory file index.
pub type FileIndexRow = Common::Notice::Container<FileIndexKind>;

impl ContractFileIndex {
	/// Stable NoticeID for the one in-memory file index.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingFileIndex:Land")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> FileIndexRow {
		FileIndexRow::From_Body(self.Notice_ID(), self)
	}
}

/// Persisted JSON shape of one symbol location; preserves the file_index.json
/// wire shape.
#[derive(serde::Serialize, serde::Deserialize)]
struct PersistedSymbolLocation {
	file_path: PathBuf,

	line: u32,

	symbol: SymbolInfoBody,
}

impl PersistedSymbolLocation {
	fn From_Row(Row: &SymbolLocation) -> Self {
		Self {
			file_path: Row.Body.file_path.clone(),

			line: Row.Body.line,

			symbol: Row.Body.symbol.Body.clone(),
		}
	}

	fn Into_Row(self) -> SymbolLocation {
		SymbolLocationBody {
			file_path: self.file_path,

			line: self.line,

			symbol: self.symbol.Into_Row(),
		}
		.Into_Row()
	}
}

/// Persisted JSON shape of the in-memory index; rows serialize through their
/// bodies unchanged.
#[derive(serde::Serialize, serde::Deserialize)]
struct PersistedFileIndex {
	files: BBTreeMap<PathBuf, FileMetadataBody>,

	content_index: BBTreeMap<String, Vec<PathBuf>>,

	symbol_index: BBTreeMap<String, Vec<PersistedSymbolLocation>>,

	file_symbols: BBTreeMap<PathBuf, Vec<SymbolInfoBody>>,

	last_updated: chrono::DateTime<chrono::Utc>,

	index_version: String,

	index_checksum: String,
}

impl PersistedFileIndex {
	fn From_Body(Index: &ContractFileIndex) -> Self {
		Self {
			files: Index
				.files
				.iter()
				.map(|(Each, Metadata)| (Each.clone(), Metadata.Body.clone()))
				.collect(),

			content_index: Index.content_index.clone(),

			symbol_index: Index
				.symbol_index
				.iter()
				.map(|(Each, Locations)| {
					(
						Each.clone(),
						Locations
							.iter()
							.map(PersistedSymbolLocation::From_Row)
							.collect(),
					)
				})
				.collect(),

			file_symbols: Index
				.file_symbols
				.iter()
				.map(|(Each, Symbols)| {
					(
						Each.clone(),
						Symbols
							.iter()
							.map(|Symbol| Symbol.Body.clone())
							.collect(),
					)
				})
				.collect(),

			last_updated: Index.last_updated,

			index_version: Index.index_version.clone(),

			index_checksum: Index.index_checksum.clone(),
		}
	}

	fn Into_Body(self) -> ContractFileIndex {
		ContractFileIndex {
			files: self
				.files
				.into_iter()
				.map(|(Each, Metadata)| (Each, Metadata.Into_Row()))
				.collect(),

			content_index: self.content_index,

			symbol_index: self
				.symbol_index
				.into_iter()
				.map(|(Each, Locations)| {
					(
						Each,
						Locations
							.into_iter()
							.map(PersistedSymbolLocation::Into_Row)
							.collect(),
					)
				})
				.collect(),

			file_symbols: self
				.file_symbols
				.into_iter()
				.map(|(Each, Symbols)| {
					(
						Each,
						Symbols
							.into_iter()
							.map(|Symbol| Symbol.Into_Row())
							.collect(),
					)
				})
				.collect(),

			last_updated: self.last_updated,

			index_version: self.index_version,

			index_checksum: self.index_checksum,
		}
	}
}

impl Serialize for ContractFileIndex {
	fn serialize<S: serde::Serializer>(
		&self,

		Serializer: S,
	) -> Result<S::Ok, S::Error> {
		PersistedFileIndex::From_Body(self).serialize(Serializer)
	}
}

impl<'de> Deserialize<'de> for ContractFileIndex {
	fn deserialize<D: serde::Deserializer<'de>>(
		Deserializer: D,
	) -> Result<Self, D::Error> {
		PersistedFileIndex::deserialize(Deserializer)
			.map(PersistedFileIndex::Into_Body)
	}
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use super::{
	FileMetadata::{
		ContractFileMetadata as FileMetadataBody,
		FileMetadataRow as FileMetadata,
	},
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolLocation::{
		ContractSymbolLocation as SymbolLocationBody,
		SymbolLocationRow as SymbolLocation,
	},
};
