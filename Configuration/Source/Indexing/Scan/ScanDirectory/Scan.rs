//! # LibraryAir::Indexing::Scan::ScanDirectory::Scan: directory scanning, deletion cleanup, permission checks and pattern matches

#[path = "Scan/ScanDirectoryResult.rs"]
pub mod ScanDirectoryResult;

#[path = "Scan/Verdict.rs"]
pub mod Verdict;

#[path = "Scan/ScanDirectory.rs"]
pub mod ScanDirectory;

#[path = "Scan/ScanAndRemoveDeleted.rs"]
pub mod ScanAndRemoveDeleted;

#[path = "Scan/CheckDirectoryPermissions.rs"]
pub mod CheckDirectoryPermissions;

#[path = "Scan/MatchesPatterns.rs"]
pub mod MatchesPatterns;
