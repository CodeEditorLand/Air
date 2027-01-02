//! # LibraryAir::Indexing::Background::Max: watcher, debounce and periodic re-index task setup and teardown

#[path = "Max/MaxWatchProcessors.rs"]
pub mod MaxWatchProcessors;

#[path = "Max/BackgroundIndexerContext.rs"]
pub mod BackgroundIndexerContext;

#[path = "Max/StartFileWatcher.rs"]
pub mod StartFileWatcher;

#[path = "Max/StartDebounceProcessor.rs"]
pub mod StartDebounceProcessor;

#[path = "Max/StartBackgroundTasks.rs"]
pub mod StartBackgroundTasks;

#[path = "Max/StopBackgroundTasks.rs"]
pub mod StopBackgroundTasks;

#[path = "Max/StopFileWatcher.rs"]
pub mod StopFileWatcher;
