//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Tick: debounce and periodic timer tick handling
//!
//! ## Contract
//!
//! - `Debounce_Tick` handles `Command::Debounce_Tick`: flush aged changes, then
//!   re-arm for the earliest remaining cutoff when needed.
//! - `Periodic_Tick` handles `Command::Periodic_Tick`: admit one full scan when
//!   enabled, uncorrupted and idle, then arm the next interval.
//!
//! ## Limits
//!
//! - A tick for a stale generation, a closed owner or a disabled run is
//!   ignored.

#[path = "Tick/Debounce_Tick.rs"]
pub mod Debounce_Tick;

#[path = "Tick/Periodic_Tick.rs"]
pub mod Periodic_Tick;
