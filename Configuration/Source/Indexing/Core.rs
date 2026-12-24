//! # LibraryAir::Indexing::Core: indexing state, scanning, content and store
//!
//! Router for the core indexing children; each child owns its contract.

#[path = "State.rs"]
pub mod State;

#[path = "Scan.rs"]
pub mod Scan;

#[path = "Process.rs"]
pub mod Process;

#[path = "Language.rs"]
pub mod Language;

#[path = "Store.rs"]
pub mod Store;

#[path = "FileIndexer.rs"]
pub mod FileIndexer;
