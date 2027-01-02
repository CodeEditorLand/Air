//! # LibraryAir::Indexing::Background::ReactorIndexer::Session: single-owner actor state, operation flights and completion forwarding
//!
//! ## Contract
//!
//! - `Job::Enum` and `Job::Kind::Fn`: one admitted job payload and its closed
//!   job-kind label used in ledger rows and events.
//! - `Flight::Struct`: one in-flight job plus every caller coalesced onto it.
//! - `Timers::Struct`: owned debounce and periodic timers aborted on stop,
//!   shutdown or reschedule.
//! - `Stop_Reply::Struct`: reply to `Handle::Struct::Stop` and
//!   `Handle::Struct::Shutdown`.
//! - `Watcher_Slot::Struct`: one watcher slot owned by the actor (or in transit
//!   inside an `Outcome::Report::Struct`); `New::Fn` wraps a created watcher,
//!   `Close::Fn` takes and drops it and `Is_Open::Fn` reports whether it is
//!   still stored.
//! - `Forward::Struct` and `Forward::ImplProactor`: the
//!   `Reactor::Actor::Proactor` that forwards `Operations` completions into the
//!   owner's bounded mailbox.
//! - `Actor_Slot::Type` and `Slot_Lock::Fn`: the shared actor-handle slot and
//!   its poison-tolerant lock used by startup, shutdown and the watcher
//!   callback.
//! - `Owner::Struct`: the single owner of background indexing state and jobs;
//!   its leaves hold the published view (`View`), timer control (`Timer`),
//!   admission (`Admission`), pending flushing (`Pending`), command handling
//!   (`Command`, `Tick`), completion folding (`Completion`), watcher closing
//!   (`Close_Watcher`) and the reactor trait implementation (`ImplReactor`).
//!
//! ## Limits
//!
//! - One owner mutates all actor state; readers only see the published
//!   snapshot. The actor never awaits I/O in its handler; job work runs on
//!   `Operations`.

#[path = "Session/Job.rs"]
pub mod Job;

#[path = "Session/Flight.rs"]
pub mod Flight;

#[path = "Session/Timers.rs"]
pub mod Timers;

#[path = "Session/Stop_Reply.rs"]
pub mod Stop_Reply;

#[path = "Session/Watcher_Slot.rs"]
pub mod Watcher_Slot;

#[path = "Session/Forward.rs"]
pub mod Forward;

#[path = "Session/Actor_Slot.rs"]
pub mod Actor_Slot;

#[path = "Session/Slot_Lock.rs"]
pub mod Slot_Lock;

#[path = "Session/Owner.rs"]
pub mod Owner;
