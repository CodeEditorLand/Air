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

#[path = "Validate/GetPermissionsString.rs"]
pub mod GetPermissionsString;

#[path = "Validate/ValidateFileSize.rs"]
pub mod ValidateFileSize;

#[path = "Validate/ValidateIndexSize.rs"]
pub mod ValidateIndexSize;
