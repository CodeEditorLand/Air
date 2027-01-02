//! # LibraryAir::Indexing::Store::StoreEntry::Save: index save/load, creation, directory setup and corruption backup

#[path = "Save/SaveIndex.rs"]
pub mod SaveIndex;

#[path = "Save/LoadIndex.rs"]
pub mod LoadIndex;

#[path = "Save/LoadOrCreateIndex.rs"]
pub mod LoadOrCreateIndex;

#[path = "Save/CreateNewIndex.rs"]
pub mod CreateNewIndex;

#[path = "Save/EnsureIndexDirectory.rs"]
pub mod EnsureIndexDirectory;

#[path = "Save/BackupCorruptedIndex.rs"]
pub mod BackupCorruptedIndex;
