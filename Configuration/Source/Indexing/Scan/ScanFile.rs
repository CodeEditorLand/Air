//! # LibraryAir::Indexing::Scan::ScanFile: scan one file for indexing
//!
//! ## Contract
//!
//! - `Read::IndexFileInternal(<FilePath>, <Config>, <Patterns>) ->
//!   Result<(FileMetadataRow, Vec<SymbolInfoRow>)>`: reads metadata and content (30 s
//!   timeout), rejects files over `MaxFileSizeMb`, computes the SHA-256
//!   checksum, detects encoding, MIME type and language, extracts symbols for
//!   detected languages, counts newlines for `text/` MIME types and returns the
//!   metadata with the symbols.
//! - `Read::ValidateFileAccess(<FilePath>) -> bool`: checks metadata and open
//!   on a blocking thread.
//! - `Check::CalculateChecksum(<Content>) -> String`: lowercase SHA-256 hex.
//! - `Check::GetPermissionsString(<Metadata>) -> String`: nine `rwx` characters
//!   on Unix, `--------` elsewhere.
//! - `Read::ScanFileMetadata(<FilePath>) -> Result<FileMetadataRow>`: metadata
//!   only, with empty checksum, no encoding, language or line count, and
//!   `application/octet-stream` MIME type.
//! - `Read::FileModifiedSince`, `Read::GetFileSize`, `Check::IsTextFile` and
//!   `Check::IsBinaryFile`: single-file checks.
//! - Refuses oversized, unreadable or timed-out files:
//!   `Read::IndexFileInternal` returns `AirError::FileSystem` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Symbol extraction is only attempted for languages with a registered parser
//!   (Rust, TypeScript, JavaScript); other languages yield no symbols.
//! - Symbolic links are read and flagged in `is_symlink`, not refused.
//! - `Read::IndexFileInternal` ignores its `Patterns` parameter.
//! - `line_count` is newline count plus one for `text/` MIME types, so a file
//!   ending in a newline counts one extra line.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "ScanFile/Check.rs"]
pub mod Check;

#[path = "ScanFile/Read.rs"]
pub mod Read;
