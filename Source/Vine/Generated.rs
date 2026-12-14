//! Generated gRPC code for the Air service
//!
//! `Build.rs` generates the bindings from `Proto/Air.proto` into `OUT_DIR` on
//! every build. Consumers reach them as `Vine::Generated::air::...`.
//!
//! The module is declared inline and filled by `include!`, not by `pub mod
//! air;` pointing at a file. A `mod` declaration is resolved by every tool that
//! parses the tree - `cargo fmt`, an editor, a doc build - none of which runs
//! build scripts first, so declaring a file that only exists after a build made
//! the crate unparseable on a clean checkout. `include!` is not expanded by
//! those tools, and the path it names is `OUT_DIR`, which no source file has to
//! hold.
//!
//! Schema index: this module declares its one child and holds no definition of
//! its own.

pub mod air {

	include!(concat!(env!("OUT_DIR"), "/air.rs"));
}
