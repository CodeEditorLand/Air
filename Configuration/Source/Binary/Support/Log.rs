//! # LibraryAir::Binary::Log: daemon log file discovery and tailing

//! ## Contract
//!
//! - `ResolveLogFile`, `NewestLogFile`, `NewestLogFileForPrefix`,
//!   `LogLineMatches`, `PrintLogTail` and `FollowLogFile`: resolve, filter
//!   and stream daemon log files for the `logs` CLI verb.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

#[path = "Log/ResolveLogFile.rs"]
pub mod ResolveLogFile;

#[path = "Log/NewestLogFileForPrefix.rs"]
pub mod NewestLogFileForPrefix;

#[path = "Log/NewestLogFile.rs"]
pub mod NewestLogFile;

#[path = "Log/LogLineMatches.rs"]
pub mod LogLineMatches;

#[path = "Log/PrintLogTail.rs"]
pub mod PrintLogTail;

#[path = "Log/FollowLogFile.rs"]
pub mod FollowLogFile;
