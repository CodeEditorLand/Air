//! # LibraryAir::Indexing::Runtime: watch, background and result types
//!
//! Router for the runtime indexing children; each child owns its contract.

#[path = "Watch.rs"]
pub mod Watch;

#[path = "Background.rs"]
pub mod Background;

#[path = "IndexResult.rs"]
pub mod IndexResult;
