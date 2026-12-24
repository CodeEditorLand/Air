//! # LibraryAir::Indexing::Scan::ScanFile::Read: single-file scans
//!
//! ## Contract
//!
//! - `IndexFileInternal`, `ValidateFileAccess`, `ScanFileMetadata`,
//!   `FileModifiedSince` and `GetFileSize`: read and probe one file for the
//!   indexer.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its scan.

pub mod IndexFileInternal;

pub mod ValidateFileAccess;

pub mod ScanFileMetadata;

pub mod FileModifiedSince;

pub mod GetFileSize;
