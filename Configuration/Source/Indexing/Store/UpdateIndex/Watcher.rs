//! # LibraryAir::Indexing::Store::UpdateIndex::Watcher: watcher cleanup, index rebuild, validation and repair

#[path = "Watcher/WatcherEventResult.rs"]
pub mod WatcherEventResult;

#[path = "Watcher/CleanupRemovedFiles.rs"]
pub mod CleanupRemovedFiles;

#[path = "Watcher/RebuildIndex.rs"]
pub mod RebuildIndex;

#[path = "Watcher/ValidateAndRepairIndex.rs"]
pub mod ValidateAndRepairIndex;

#[path = "Watcher/RepairResult.rs"]
pub mod RepairResult;
