//! # LibraryAir::Client::AirClient::DTO::Files: Files category router
//!
//! ## Contract
//!
//! - Declares the `Files` children of `LibraryAir::Client::AirClient::DTO`:
//!   `ExtendedFileInfo`, `FileInfo`, `FileResult`, `IndexInfo`,
//!   `ResourceUsage`; each is read from `DTO/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "ExtendedFileInfo.rs"]
pub mod ExtendedFileInfo;

#[path = "FileInfo.rs"]
pub mod FileInfo;

#[path = "FileResult.rs"]
pub mod FileResult;

#[path = "IndexInfo.rs"]
pub mod IndexInfo;

#[path = "ResourceUsage.rs"]
pub mod ResourceUsage;
