//! # LibraryAir::Indexing::Scan: scanning for file indexing
//!
//! ## Contract
//!
//! - `ScanDirectory` and `ScanFile`: child modules for directory discovery and
//!   single-file metadata extraction.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ScanDirectory` and `ScanFile`
//!   own their filesystem behaviour.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

#[path = "Scan/ScanDirectory.rs"]
pub mod ScanDirectory;

#[path = "Scan/ScanFile.rs"]
pub mod ScanFile;
