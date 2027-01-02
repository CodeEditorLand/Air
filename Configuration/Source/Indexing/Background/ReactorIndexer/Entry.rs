//! # LibraryAir::Indexing::Background::ReactorIndexer::Entry: owner startup, environment opt-in gate and legacy-shaped routing
//!
//! ## Contract
//!
//! - `Start::Fn`: spawn one background indexing owner on the current Tokio
//!   runtime; `Sink` receives typed transition events in outbox order.
//! - `Gate_Env::Const`: the `LAND_REACTOR_INDEXING` environment switch for the
//!   opt-in background indexing owner.
//! - `Requested::Fn` and `Requested_From::Fn`: whether the opt-in owner is
//!   requested (`LAND_REACTOR_INDEXING` truthy: `1`, `true`, `on`, `yes` or
//!   `enabled`).
//! - `StartAll::Fn` and `StopAll::Fn`: route background indexing through the
//!   owner stored on the context; `StartAll` returns legacy-shaped handles
//!   `Ok((None, None))` because the stored handle owns the task lifetimes.
//!
//! ## Limits
//!
//! - `Start` requires a Tokio runtime context; it panics otherwise, matching
//!   `Reactor::Actor::spawn`.
//! - Off by default, so `StartAll`/`StopAll` keep the legacy path.

#[path = "Entry/Gate_Env.rs"]
pub mod Gate_Env;

#[path = "Entry/Requested.rs"]
pub mod Requested;

#[path = "Entry/Requested_From.rs"]
pub mod Requested_From;

#[path = "Entry/Start.rs"]
pub mod Start;

#[path = "Entry/StartAll.rs"]
pub mod StartAll;

#[path = "Entry/StopAll.rs"]
pub mod StopAll;
