//! # LibraryAir::Indexing::State::CreateState::Contract: index state records
//!
//! ## Contract
//!
//! - `SymbolInfo`, `SymbolKind`, `SymbolLocation`, `FileMetadata`, `FileIndex`
//!   and `MaxFileSizeBytes`: the serialisable index state types and the
//!   per-file size ceiling.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the `Build` and `Validate`
//!   children own construction and checks.

pub mod MaxFileSizeBytes;

pub mod SymbolInfo;

pub mod SymbolKind;

pub mod SymbolLocation;

pub mod FileMetadata;

pub mod FileIndex;
