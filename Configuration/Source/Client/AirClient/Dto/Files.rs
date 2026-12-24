//! # LibraryAir::Client::AirClient::Dto::Files: Files category router
//!
//! ## Contract
//!
//! - Declares the `Files` children of `LibraryAir::Client::AirClient::Dto`:
//!   `ExtendedFileInfo`, `FileInfo`, `FileResult`, `IndexInfo`,
//!   `ResourceUsage`; each is read from `Dto/<Child>.rs`.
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
