//! # LibraryAir::Indexing::Watch::Processed: processed change type, watch path filtering and ignored patterns

#[path = "Processed/ProcessedChange.rs"]
pub mod ProcessedChange;

#[path = "Processed/EventKindToChangeType.rs"]
pub mod EventKindToChangeType;

#[path = "Processed/ShouldWatchPath.rs"]
pub mod ShouldWatchPath;

#[path = "Processed/GetDefaultIgnoredPatterns.rs"]
pub mod GetDefaultIgnoredPatterns;

#[path = "Processed/ValidateWatchPath.rs"]
pub mod ValidateWatchPath;
