//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Watcher_Slot: one watcher slot owned by the actor or in transit inside a report

/// One watcher slot owned by the actor (or in transit inside a `Report`).
pub struct Struct(std::sync::Mutex<Option<notify::RecommendedWatcher>>);

#[path = "Watcher_Slot/New.rs"]
pub mod New;

#[path = "Watcher_Slot/Close.rs"]
pub mod Close;

#[path = "Watcher_Slot/Is_Open.rs"]
pub mod Is_Open;

#[path = "Watcher_Slot/ImplDebug.rs"]
pub mod ImplDebug;
