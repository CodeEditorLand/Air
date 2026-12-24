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

#[path = "Read/IndexFileInternal.rs"]
pub mod IndexFileInternal;

#[path = "Read/ValidateFileAccess.rs"]
pub mod ValidateFileAccess;

#[path = "Read/ScanFileMetadata.rs"]
pub mod ScanFileMetadata;

#[path = "Read/FileModifiedSince.rs"]
pub mod FileModifiedSince;

#[path = "Read/GetFileSize.rs"]
pub mod GetFileSize;
