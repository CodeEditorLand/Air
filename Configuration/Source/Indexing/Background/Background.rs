//! # LibraryAir::Indexing::Background::Background: background watcher, debounce and periodic re-index tasks and status

#[path = "Background/BackgroundTask.rs"]
pub mod BackgroundTask;

#[path = "Background/GetWatcherStatus.rs"]
pub mod GetWatcherStatus;

#[path = "Background/WatcherStatus.rs"]
pub mod WatcherStatus;

#[path = "Background/StartAll.rs"]
pub mod StartAll;

#[path = "Background/StopAll.rs"]
pub mod StopAll;

#[path = "Background/ConfigWatchEnabled.rs"]
pub mod ConfigWatchEnabled;
