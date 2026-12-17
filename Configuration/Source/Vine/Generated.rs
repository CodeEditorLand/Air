//! # Air::Vine::Generated: generated gRPC code for the Air service
//!
//! ## What this is
//!
//! The `air` module filled by `include!` from `OUT_DIR/air.rs`, generated from
//! `Proto/Air.proto` by `Build.rs` on every build; `include!` (not `pub mod
//! air;`) keeps the crate parseable on a clean checkout because tools that
//! parse the tree do not run build scripts.
//!
//! ## What it refuses
//!
//! - A hand-edited binding: the only content is the generated file; consumers
//!   reach it as `Vine::Generated::air::...`.
//! Schema index: this module declares its one child and holds no definition of
//! its own.

pub mod air {

	include!(concat!(env!("OUT_DIR"), "/air.rs"));
}
