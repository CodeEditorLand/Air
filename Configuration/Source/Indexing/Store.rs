//! # LibraryAir::Indexing::Store: storage for file indexing
//!
//! ## Contract
//!
//! - `StoreEntry` (load, save and backup), `QueryIndex` (search) and
//!   `UpdateIndex` (incremental updates): child modules of Air's index storage.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the store children own
//!   persistence and query behaviour.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

#[path = "Store/StoreEntry.rs"]
pub mod StoreEntry;

#[path = "Store/QueryIndex.rs"]
pub mod QueryIndex;

#[path = "Store/UpdateIndex.rs"]
pub mod UpdateIndex;
