//! # LibraryAir::Indexing::State::CreateState::Contract: index state records
//!
//! ## Contract
//!
//! - `SymbolInfo`, `SymbolKind`, `SymbolLocation`, `FileMetadata`, `FileIndex`
//!   and `MaxFileSizeBytes`: the index state rows `SymbolInfoRow`,
//!   `SymbolLocationRow`, `FileMetadataRow` and `FileIndexRow` (Container rows
//!   over their bodies), the `SymbolKind` values and the per-file size
//!   ceiling.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the `Build` and `Validate`
//!   children own construction and checks.

#[path = "Contract/MaxFileSizeBytes.rs"]
pub mod MaxFileSizeBytes;

#[path = "Contract/SymbolInfo.rs"]
pub mod SymbolInfo;

#[path = "Contract/SymbolKind.rs"]
pub mod SymbolKind;

#[path = "Contract/SymbolLocation.rs"]
pub mod SymbolLocation;

#[path = "Contract/FileMetadata.rs"]
pub mod FileMetadata;

#[path = "Contract/FileIndex.rs"]
pub mod FileIndex;
