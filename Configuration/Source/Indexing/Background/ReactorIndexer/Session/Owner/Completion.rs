//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Completion: folding settled Operations outcomes into flights and ledgers
//!
//! ## Contract
//!
//! - `Completed` handles `Command::Completed`: settle the live flight or reject
//!   a stale completion without applying it.
//! - `Settle` settles one admitted job: counters, watcher installation, ledger,
//!   event, waiters, published snapshot, then retry pending debounced work.
//! - `Stale_Completion` records a completion that no live flight (or no live
//!   generation) owns.
//!
//! ## Limits
//!
//! - Late completions for superseded work are recorded as stale, never applied.

#[path = "Completion/Completed.rs"]
pub mod Completed;

#[path = "Completion/Settle.rs"]
pub mod Settle;

#[path = "Completion/Stale_Completion.rs"]
pub mod Stale_Completion;
