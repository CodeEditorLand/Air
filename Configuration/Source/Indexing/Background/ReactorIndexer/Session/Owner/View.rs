//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::View: state reads, counters, published view and ledger bookkeeping
//!
//! ## Contract
//!
//! - `Actor` clones the actor's self-handle when the runner has started.
//! - `Is_Corrupted` reads the context's corruption flag.
//! - `Snapshot_Counters` folds the watcher callback's overflow counter into the
//!   lifecycle counters.
//! - `Publish` rebuilds the immutable snapshot after every state transition and
//!   publishes it through `Latest`.
//! - `Record` appends one row to the bounded outcome ledger.
//!
//! ## Limits
//!
//! - Every transition calls `Publish`; no reader sees partial state.

#[path = "View/Actor.rs"]
pub mod Actor;

#[path = "View/Is_Corrupted.rs"]
pub mod Is_Corrupted;

#[path = "View/Snapshot_Counters.rs"]
pub mod Snapshot_Counters;

#[path = "View/Publish.rs"]
pub mod Publish;

#[path = "View/Record.rs"]
pub mod Record;
