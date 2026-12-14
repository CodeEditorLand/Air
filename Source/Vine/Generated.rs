//! Generated gRPC code for the Air service
//!
//! The bindings are generated from `Proto/Air.proto` by this crate's `build.rs`
//! into `OUT_DIR`, so they are derived on every build rather than checked in.
//! Consumers reach them as `Vine::Generated::air::...`.
//!
//! Schema index: this module declares its one child and holds no definition of
//! its own.

pub mod air {
	include!(concat!(env!("OUT_DIR"), "/air.rs"));
}
