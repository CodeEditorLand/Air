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

#[path = "Check/CalculateChecksum.rs"]
pub mod CalculateChecksum;

#[path = "Check/GetPermissionsString.rs"]
pub mod GetPermissionsString;

#[path = "Check/IsTextFile.rs"]
pub mod IsTextFile;

#[path = "Check/IsBinaryFile.rs"]
pub mod IsBinaryFile;
