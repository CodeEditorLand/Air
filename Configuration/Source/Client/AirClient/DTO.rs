//! # LibraryAir::Client::AirClient::DTO: client DTO records
//!
//! ## Contract
//!
//! - `AirMetrics`, `AirStatus`, `DownloadStream`, `DownloadStreamChunk`,
//!   `ExtendedFileInfo`, `FileInfo`, `FileResult`, `IndexInfo`, `ResourceUsage`
//!   and `UpdateInfo`: the records exchanged with the Air daemon.
//! - Declares the `DTO` categories `Status` (metrics, status, download stream,
//!   download chunk and update info), `Files` (extended file info, file info,
//!   file result, index info and resource usage); each category router declares
//!   its children from `DTO/<Child>.rs`.
//! - Public re-export contract: `pub use Status::*;`, `pub use Files::*;`
//!   preserve every old path `DTO::<Child>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its record.

pub mod Status;

pub mod Files;

pub use Status::*;

pub use Files::*;
