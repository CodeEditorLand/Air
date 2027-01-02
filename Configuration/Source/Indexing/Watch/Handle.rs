//! # LibraryAir::Indexing::Watch::Handle: filesystem event handling, debouncing and change types

#[path = "Handle/HandleFileEvent.rs"]
pub mod HandleFileEvent;

#[path = "Handle/DebouncedEventHandler.rs"]
pub mod DebouncedEventHandler;

#[path = "Handle/FileChangeType.rs"]
pub mod FileChangeType;

#[path = "Handle/FileChangeInfo.rs"]
pub mod FileChangeInfo;

#[path = "Handle/ProcessedChangeResult.rs"]
pub mod ProcessedChangeResult;
