//! # LibraryAir::Indexing::Scan::ScanFile::Check: single-file classifiers
//!
//! ## Contract
//!
//! - `CalculateChecksum`, `GetPermissionsString`, `IsTextFile` and
//!   `IsBinaryFile`: checksum, permission and text/binary classifiers.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its check.

pub mod CalculateChecksum;

pub mod GetPermissionsString;

pub mod IsTextFile;

pub mod IsBinaryFile;
