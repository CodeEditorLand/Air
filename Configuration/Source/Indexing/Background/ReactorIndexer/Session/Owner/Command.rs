//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command: run lifecycle, explicit request, observation and shutdown commands
//!
//! ## Contract
//!
//! - `Start` handles `Command::Start`: begin a new run generation.
//! - `Stop` handles `Command::Stop`: end the active run generation.
//! - `Reconfigure` handles `Command::Reconfigure`: replace settings without
//!   advancing the generation.
//! - `Index_File` handles `Command::IndexFile`: admit, coalesce onto a live
//!   flight for the same path, or refuse.
//! - `Index_Batch` handles `Command::IndexBatch`: admit or refuse one explicit
//!   batch.
//! - `Drain` handles `Command::Drain`: flush every pending change now and await
//!   the batch report through the caller's waiter.
//! - `Observe` handles `Command::Observe`: coalesce watcher changes into the
//!   bounded pending map and arm the debounce timer.
//! - `Shutdown` handles `Command::Shutdown`: terminal graceful transition.
//!
//! ## Limits
//!
//! - Every command is handled synchronously on the owner; no command awaits
//!   I/O.

#[path = "Command/Start.rs"]
pub mod Start;

#[path = "Command/Stop.rs"]
pub mod Stop;

#[path = "Command/Reconfigure.rs"]
pub mod Reconfigure;

#[path = "Command/Index_File.rs"]
pub mod Index_File;

#[path = "Command/Index_Batch.rs"]
pub mod Index_Batch;

#[path = "Command/Drain.rs"]
pub mod Drain;

#[path = "Command/Observe.rs"]
pub mod Observe;

#[path = "Command/Shutdown.rs"]
pub mod Shutdown;
