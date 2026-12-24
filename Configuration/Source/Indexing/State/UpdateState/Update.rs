//! # Update: grouped children

#[path = "Update/UpdateContentIndex.rs"]
pub mod UpdateContentIndex;

#[path = "Update/CleanupOrphanedEntries.rs"]
pub mod CleanupOrphanedEntries;

#[path = "Update/MergeIndexes.rs"]
pub mod MergeIndexes;

#[path = "Update/ValidateIndexConsistency.rs"]
pub mod ValidateIndexConsistency;

#[path = "Update/GetIndexSizeEstimate.rs"]
pub mod GetIndexSizeEstimate;

#[path = "Update/NeedsUpdate.rs"]
pub mod NeedsUpdate;
