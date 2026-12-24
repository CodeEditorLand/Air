//! # LibraryAir::Indexing::State::CreateState::Build: index state constructors
//!
//! ## Contract
//!
//! - `CreateNewIndex`, `GenerateIndexVersion`, `CalculateIndexChecksum`,
//!   `CreateFileMetadata`, `CreateSymbolInfo` and `CreateSymbolLocation`: the
//!   constructors and checksum helper for index state records.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its builder.

pub mod CreateNewIndex;

pub mod GenerateIndexVersion;

pub mod CalculateIndexChecksum;

pub mod CreateFileMetadata;

pub mod CreateSymbolInfo;

pub mod CreateSymbolLocation;
