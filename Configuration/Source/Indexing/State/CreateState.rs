//! # LibraryAir::Indexing::State::CreateState: construct index state
//!
//! ## Contract
//!
//! - `SymbolInfo`, `SymbolKind`, `SymbolLocation`, `FileMetadata` and
//!   `FileIndex`: serialisable index state types; `SymbolKind` values 0-25
//!   follow the VS Code symbol-kind numbering.
//! - `CreateNewIndex() -> FileIndex`: empty maps, generated version,
//!   `Utc::now()` update time and an empty checksum.
//! - `GenerateIndexVersion() -> String`: `{CARGO_PKG_VERSION}-{unix seconds}`.
//! - `CalculateIndexChecksum(&FileIndex) -> Result<String>`: SHA-256 hex over
//!   the file count, content-index length, symbol-index length and
//!   `last_updated` timestamp; never fails.
//! - `CreateFileMetadata`, `CreateSymbolInfo` and `CreateSymbolLocation`: fill
//!   the structs from their arguments, stamping `indexed_at` with the current
//!   time.
//! - `GetPermissionsString(<Metadata>) -> String`: nine `rwx` characters on
//!   Unix, `--------` elsewhere.
//! - Refuses a file over 100 MiB: `ValidateFileSize` returns
//!   `AirError::FileSystem` (mechanism: `Result`).
//! - Refuses an index over 1,000,000 files or 10,000,000 symbols:
//!   `ValidateIndexSize` returns `AirError::Internal` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `CalculateIndexChecksum` covers only the four values above, not file
//!   contents, metadata or symbol names; the comparison against it happens in
//!   `StoreEntry::LoadIndex`, not here.
//! - `CreateSymbolInfo` and `CreateFileMetadata` validate none of their
//!   arguments.
//! - `ValidateIndexSize` counts symbols from `file_symbols`, not
//!   `symbol_index`.

use std::{collections::HashMap, path::PathBuf};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use serde::{Deserialize, Serialize};

use sha2::{Digest, Sha256};

use crate::{AirError, Result};

/// Maximum file size allowed for indexing: 100 MiB.
pub const MaxFileSizeBytes:u64 = 100 * 1024 * 1024;

/// Symbol information extracted from files for the outline view and
/// go-to-symbol.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolInfo {

	/// Symbol name (function, class, variable, etc.).
	pub name:String,

	/// Symbol kind (function, class, struct, interface, etc.).
	pub kind:SymbolKind,

	/// 1-based line number where the symbol is defined.
	pub line:u32,

	/// Column of the symbol's keyword in the source line.
	pub column:u32,

	/// Fully qualified path built by the parser.
	pub full_path:String,
}

/// Symbol kind using the VS Code `SymbolKind` numbering 0-25.
#[derive(Debug, Clone, Serialize, Deserialize, Hash, Eq, PartialEq)]
pub enum SymbolKind {

	/// File symbol kind (0).
	File = 0,

	/// Module symbol kind (1).
	Module = 1,

	/// Namespace symbol kind (2).
	Namespace = 2,

	/// Package symbol kind (3).
	Package = 3,

	/// Class symbol kind (4).
	Class = 4,

	/// Method symbol kind (5).
	Method = 5,

	/// Property symbol kind (6).
	Property = 6,

	/// Field symbol kind (7).
	Field = 7,

	/// Constructor symbol kind (8).
	Constructor = 8,

	/// Enum symbol kind (9).
	Enum = 9,

	/// Interface symbol kind (10).
	Interface = 10,

	/// Function symbol kind (11).
	Function = 11,

	/// Variable symbol kind (12).
	Variable = 12,

	/// Constant symbol kind (13).
	Constant = 13,

	/// String symbol kind (14).
	String = 14,

	/// Number symbol kind (15).
	Number = 15,

	/// Boolean symbol kind (16).
	Boolean = 16,

	/// Array symbol kind (17).
	Array = 17,

	/// Object symbol kind (18).
	Object = 18,

	/// Key symbol kind (19).
	Key = 19,

	/// Null symbol kind (20).
	Null = 20,

	/// Enum member symbol kind (21).
	EnumMember = 21,

	/// Struct symbol kind (22).
	Struct = 22,

	/// Event symbol kind (23).
	Event = 23,

	/// Operator symbol kind (24).
	Operator = 24,

	/// Type parameter symbol kind (25).
	TypeParameter = 25,
}

/// One symbol's file, line and full record, used in the symbol index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolLocation {

	/// File containing the symbol.
	pub file_path:PathBuf,

	/// Line number of the symbol.
	pub line:u32,

	/// Symbol information.
	pub symbol:SymbolInfo,
}

/// One indexed file's metadata and extraction summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {

	/// File path.
	pub path:PathBuf,

	/// File size in bytes.
	pub size:u64,

	/// Last modification timestamp.
	pub modified:chrono::DateTime<chrono::Utc>,

	/// MIME type.
	pub mime_type:String,

	/// Detected programming language.
	pub language:Option<String>,

	/// Line count for text files.
	pub line_count:Option<u32>,

	/// SHA-256 checksum for change detection.
	pub checksum:String,

	/// Whether the file is a symbolic link.
	pub is_symlink:bool,

	/// File permissions (format: `rwxrwxrwx`).
	pub permissions:String,

	/// File encoding (UTF-8, ASCII, etc.).
	pub encoding:Option<String>,

	/// Last indexed timestamp.
	pub indexed_at:chrono::DateTime<chrono::Utc>,

	/// Number of symbols extracted.
	pub symbol_count:u32,
}

/// The whole in-memory file index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileIndex {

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

/// Create a new empty index with a generated version, current update time
/// and an empty checksum.
pub fn CreateNewIndex() -> FileIndex {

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

/// Return `{CARGO_PKG_VERSION}-{unix seconds}`.
pub fn GenerateIndexVersion() -> String {

	format!("{}-{}", env!("CARGO_PKG_VERSION"), chrono::Utc::now().timestamp())
}

/// Hash the file count, content-index length, symbol-index length and
/// `last_updated` timestamp with SHA-256, returning lowercase hex.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the store call surface.
pub fn CalculateIndexChecksum(index:&FileIndex) -> Result<String> {

	let checksum_input = format!(
		"{}:{}:{}:{}",

		index.files.len(),

		index.content_index.len(),

		index.symbol_index.len(),

		index.last_updated.timestamp()
	);

	let mut hasher = Sha256::new();

	hasher.update(checksum_input.as_bytes());

	// sha2 0.11: digest output is `hybrid_array::Array` which has no
	// `LowerHex` impl; `hex::encode` is the 1:1 replacement.
	Ok(hex::encode(hasher.finalize()))
}

/// Build a `FileMetadata` from its fields, stamping `indexed_at` with the
/// current time.
pub fn CreateFileMetadata(
	path:PathBuf,

	size:u64,

	modified:chrono::DateTime<chrono::Utc>,

	mime_type:String,

	language:Option<String>,

	line_count:Option<u32>,

	checksum:String,

	is_symlink:bool,

	permissions:String,

	encoding:Option<String>,

	symbol_count:u32,
) -> FileMetadata {

	FileMetadata {
		checksum,

		encoding,

		indexed_at:chrono::Utc::now(),

		is_symlink,

		language,

		line_count,

		mime_type,

		modified,

		path,

		permissions,

		size,

		symbol_count,
	}
}

/// Build a `SymbolInfo` from its fields without validation.
pub fn CreateSymbolInfo(
	name:String,

	kind:SymbolKind,

	line:u32,

	column:u32,

	full_path:String,
) -> SymbolInfo {

	SymbolInfo { column, full_path, kind, line, name }
}

/// Build a `SymbolLocation` from its fields.
pub fn CreateSymbolLocation(
	file_path:PathBuf,

	line:u32,

	symbol:SymbolInfo,
) -> SymbolLocation {

	SymbolLocation { file_path, line, symbol }
}

/// Return the nine owner/group/other `rwx` permission characters for the
/// file on Unix.
#[cfg(unix)]
pub fn GetPermissionsString(metadata:&std::fs::Metadata) -> String {

	let mode = metadata.permissions().mode();

	let mut perms = String::new();

	// Read permission
	perms.push(if mode & 0o400 != 0 { 'r' } else { '-' });

	// Write permission
	perms.push(if mode & 0o200 != 0 { 'w' } else { '-' });

	// Execute permission
	perms.push(if mode & 0o100 != 0 { 'x' } else { '-' });

	// Group permissions
	perms.push(if mode & 0o040 != 0 { 'r' } else { '-' });

	perms.push(if mode & 0o020 != 0 { 'w' } else { '-' });

	perms.push(if mode & 0o010 != 0 { 'x' } else { '-' });

	// Other permissions
	perms.push(if mode & 0o004 != 0 { 'r' } else { '-' });

	perms.push(if mode & 0o002 != 0 { 'w' } else { '-' });

	perms.push(if mode & 0o001 != 0 { 'x' } else { '-' });

	perms
}

/// Return `--------` on non-Unix systems.
#[cfg(not(unix))]
pub fn GetPermissionsString(_metadata:&std::fs::Metadata) -> String {

	"--------".to_string()
}

/// Refuse a size above `MaxFileSizeBytes`.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when `size` exceeds `MaxFileSizeBytes`.
pub fn ValidateFileSize(size:u64) -> Result<()> {

	if size > MaxFileSizeBytes {
		return Err(AirError::FileSystem(format!(
			"File size {} exceeds maximum allowed size of {} bytes",

			size, MaxFileSizeBytes
		)));
	}

	Ok(())
}

/// Refuse an index with more than 1,000,000 files or 10,000,000 symbols
/// counted from `file_symbols`.
///
/// # Errors
///
/// Returns `AirError::Internal` when either count exceeds its limit.
pub fn ValidateIndexSize(index:&FileIndex) -> Result<()> {

	const MaxIndexedFiles:usize = 1_000_000;

	const MaxSymbols:usize = 10_000_000;

	if index.files.len() > MaxIndexedFiles {
		return Err(AirError::Internal(format!(
			"Index exceeds maximum file count: {} > {}",

			index.files.len(),

			MaxIndexedFiles
		)));
	}

	let total_symbols:usize =
		index.file_symbols.values().map(|v| v.len()).sum();

	if total_symbols > MaxSymbols {
		return Err(AirError::Internal(format!(
			"Index exceeds maximum symbol count: {} > {}",

			total_symbols, MaxSymbols
		)));
	}

	Ok(())
}
