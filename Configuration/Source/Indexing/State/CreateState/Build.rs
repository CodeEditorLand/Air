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

#[path = "Build/CreateNewIndex.rs"]
pub mod CreateNewIndex;

#[path = "Build/GenerateIndexVersion.rs"]
pub mod GenerateIndexVersion;

#[path = "Build/CalculateIndexChecksum.rs"]
pub mod CalculateIndexChecksum;

#[path = "Build/CreateFileMetadata.rs"]
pub mod CreateFileMetadata;

#[path = "Build/CreateSymbolInfo.rs"]
pub mod CreateSymbolInfo;

#[path = "Build/CreateSymbolLocation.rs"]
pub mod CreateSymbolLocation;
