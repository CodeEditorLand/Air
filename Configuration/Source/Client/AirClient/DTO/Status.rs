//! # LibraryAir::Client::AirClient::DTO::Status: Status category router
//!
//! ## Contract
//!
//! - Declares the `Status` children of `LibraryAir::Client::AirClient::DTO`:
//!   `AirMetrics`, `AirStatus`, `DownloadStream`, `DownloadStreamChunk`,
//!   `UpdateInfo`; each is read from `DTO/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "AirMetrics.rs"]
pub mod AirMetrics;

#[path = "AirStatus.rs"]
pub mod AirStatus;

#[path = "DownloadStream.rs"]
pub mod DownloadStream;

#[path = "DownloadStreamChunk.rs"]
pub mod DownloadStreamChunk;

#[path = "UpdateInfo.rs"]
pub mod UpdateInfo;
