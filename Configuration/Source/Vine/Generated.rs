//! # LibraryAir::Vine::Generated: generated gRPC code for the Air service
//!
//! ## Contract
//!
//! - `air`: inline module whose entire body is
//!   `include!(concat!(env!("OUT_DIR"), "/air.rs"))`; `Build.rs` generates
//!   `air.rs` from `Proto/Air.proto` with server and client bindings and
//!   well-known types enabled.
//! - `MUST` include `OUT_DIR/air.rs` rather than declare a source module; the
//!   file exists only after `Build.rs` runs.
//! - Consumers reach the bindings as `Vine::Generated::air::...`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the generated `air` module owns
//!   the message and service bindings.
//! - The bindings are regenerated from `Proto/Air.proto` on every build; a
//!   hand-written addition to the `air` module is outside the generator.
//!
//! Because: `include!` keeps the crate parseable on a clean checkout because
//! tools that parse the tree do not run build scripts.
//!
//! Schema index: this module declares its one child and holds no definition of
//! its own.

pub mod air {
	include!(concat!(env!("OUT_DIR"), "/air.rs"));
}
