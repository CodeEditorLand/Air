//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Pending: pending debounced-change flushing and reset
//!
//! ## Contract
//!
//! - `Flush_Pending` admits aged (or, when forced, all) pending changes as one
//!   batch; a capacity refusal re-submits every ready entry for a later retry.
//! - `Reset_Pending` recreates the shared pending coalescer with the current
//!   bounds, dropping every pending path.
//!
//! ## Limits
//!
//! - Pending changes are coalesced by `Hosted::Debounce::Coalescer`; overflow is
//!   counted in `Dropped_Changes`.

#[path = "Pending/Flush_Pending.rs"]
pub mod Flush_Pending;

#[path = "Pending/Reset_Pending.rs"]
pub mod Reset_Pending;
