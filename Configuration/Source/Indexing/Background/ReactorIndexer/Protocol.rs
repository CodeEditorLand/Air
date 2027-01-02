//! # LibraryAir::Indexing::Background::ReactorIndexer::Protocol: typed session commands, observation payloads and transition events
//!
//! ## Contract
//!
//! - `Command::Enum`: typed commands accepted by the owner actor; each caller
//!   request carries its typed oneshot reply.
//! - `Observation::Struct`: one filesystem change observed by the watcher
//!   callback.
//! - `Event::Enum`: typed transition event emitted through the actor outbox.
//!
//! ## Limits
//!
//! - The actor loop never blocks; every command is handled synchronously and
//!   job work is submitted to `Operations`.

#[path = "Protocol/Command.rs"]
pub mod Command;

#[path = "Protocol/Observation.rs"]
pub mod Observation;

#[path = "Protocol/Event.rs"]
pub mod Event;
