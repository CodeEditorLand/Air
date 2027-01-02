//! # LibraryAir::Indexing::Scan::ScanDirectory::Matches: include/exclude matching, parallel directory scanning and statistics

#[path = "Matches/MatchesPattern.rs"]
pub mod MatchesPattern;

#[path = "Matches/MatchesExclude.rs"]
pub mod MatchesExclude;

#[path = "Matches/GetDefaultExcludePatterns.rs"]
pub mod GetDefaultExcludePatterns;

#[path = "Matches/ScanDirectoriesParallel.rs"]
pub mod ScanDirectoriesParallel;

#[path = "Matches/GetDirectoryStatistics.rs"]
pub mod GetDirectoryStatistics;

#[path = "Matches/DirectoryStatistics.rs"]
pub mod DirectoryStatistics;
