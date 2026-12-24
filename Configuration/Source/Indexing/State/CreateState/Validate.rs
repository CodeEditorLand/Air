//! # LibraryAir::Indexing::State::CreateState::Validate: index state checks
//!
//! ## Contract
//!
//! - `GetPermissionsString`, `ValidateFileSize` and `ValidateIndexSize`: the
//!   permission formatter and the file-size and index-size guards.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its check.

pub mod GetPermissionsString;

pub mod ValidateFileSize;

pub mod ValidateIndexSize;
