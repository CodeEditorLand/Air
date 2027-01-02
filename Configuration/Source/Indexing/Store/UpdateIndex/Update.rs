//! # LibraryAir::Indexing::Store::UpdateIndex::Update: single-file, content, batch and watcher-event index updates

#[path = "Update/UpdateSingleFile.rs"]
pub mod UpdateSingleFile;

#[path = "Update/UpdateFileContent.rs"]
pub mod UpdateFileContent;

#[path = "Update/UpdateFilesBatch.rs"]
pub mod UpdateFilesBatch;

#[path = "Update/UpdateBatchResult.rs"]
pub mod UpdateBatchResult;

#[path = "Update/ProcessWatcherEvent.rs"]
pub mod ProcessWatcherEvent;
