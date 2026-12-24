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

pub mod ResolveLogFile;

pub mod NewestLogFileForPrefix;

pub mod NewestLogFile;

pub mod LogLineMatches;

pub mod PrintLogTail;

pub mod FollowLogFile;
