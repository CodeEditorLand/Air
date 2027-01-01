//! # LibraryAir::Indexing::State::CreateState: construct index state
//!
//! ## Contract
//!
//! - `Contract::{SymbolInfo, SymbolKind, SymbolLocation, FileMetadata,
//!   FileIndex, MaxFileSizeBytes}`: the index state rows `SymbolInfoRow`,
//!   `SymbolLocationRow`, `FileMetadataRow` and `FileIndexRow` (Container
//!   rows over their bodies); `SymbolKind` values 0-25 follow the VS Code
//!   symbol-kind numbering, and `MaxFileSizeBytes` is the per-file size
//!   ceiling.
//! - `Build::CreateNewIndex() -> FileIndexRow`: empty maps, generated version,
//!   `Utc::now()` update time and an empty checksum.
//! - `Build::GenerateIndexVersion() -> String`: `{CARGO_PKG_VERSION}-{unix
//!   seconds}`.
//! - `Build::CalculateIndexChecksum(&FileIndexRow) -> Result<String>`: SHA-256 hex
//!   over the file count, content-index length, symbol-index length and
//!   `last_updated` timestamp; never fails.
//! - `Build::CreateFileMetadata`, `Build::CreateSymbolInfo` and
//!   `Build::CreateSymbolLocation`: fill the structs from their arguments,
//!   stamping `indexed_at` with the current time.
//! - `Validate::GetPermissionsString(<Metadata>) -> String`: nine `rwx`
//!   characters on Unix, `--------` elsewhere.
//! - Refuses a file over 100 MiB: `Validate::ValidateFileSize` returns
//!   `AirError::FileSystem` (mechanism: `Result`).
//! - Refuses an index over 1,000,000 files or 10,000,000 symbols:
//!   `Validate::ValidateIndexSize` returns `AirError::Internal` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `Build::CalculateIndexChecksum` covers only the four values above, not
//!   file contents, metadata or symbol names; the comparison against it happens
//!   in `StoreEntry::LoadIndex`, not here.
//! - `Build::CreateSymbolInfo` and `Build::CreateFileMetadata` validate none of
//!   their arguments.
//! - `Validate::ValidateIndexSize` counts symbols from `file_symbols`, not
//!   `symbol_index`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "CreateState/Build.rs"]
pub mod Build;

#[path = "CreateState/Contract.rs"]
pub mod Contract;

#[path = "CreateState/Validate.rs"]
pub mod Validate;
