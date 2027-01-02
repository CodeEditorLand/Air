//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Timer: owned debounce and periodic timers
//!
//! ## Contract
//!
//! - `Abort_Timers` aborts both owned timers.
//! - `Schedule_Debounce` arms (or re-arms) the single debounce timer for the
//!   current generation.
//! - `Schedule_Periodic` arms (or re-arms) the single periodic scan timer for
//!   the current generation.
//! - `Arm_Debounce_If_Needed` arms the single debounce timer when none is armed
//!   and no pending entry is already aged.
//!
//! ## Limits
//!
//! - Timers are owned `JoinHandle`s aborted on stop/shutdown/reconfigure; an
//!   already-aged pending entry is retried by the next job completion, never by
//!   a spin timer.

#[path = "Timer/Abort_Timers.rs"]
pub mod Abort_Timers;

#[path = "Timer/Schedule_Debounce.rs"]
pub mod Schedule_Debounce;

#[path = "Timer/Schedule_Periodic.rs"]
pub mod Schedule_Periodic;

#[path = "Timer/Arm_Debounce_If_Needed.rs"]
pub mod Arm_Debounce_If_Needed;
