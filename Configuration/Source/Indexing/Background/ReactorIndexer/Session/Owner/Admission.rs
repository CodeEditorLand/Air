//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Admission: job admission, refusal and supersede
//!
//! ## Contract
//!
//! - `Admit` admits one job without waiting for a permit, or refuses it.
//! - `Refuse` counts one refusal, publishes, records the event and replies to
//!   every waiter with the same message.
//! - `Supersede` cancels every live flight in `Operations`, replies to its
//!   waiters and records it as invalidated.
//!
//! ## Limits
//!
//! - Admission never waits inside the actor; refusals are counted and typed.

#[path = "Admission/Admit.rs"]
pub mod Admit;

#[path = "Admission/Refuse.rs"]
pub mod Refuse;

#[path = "Admission/Supersede.rs"]
pub mod Supersede;
