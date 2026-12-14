//! # Air::Build: bake the version and compile the gRPC surface
//!
//! ## What this is
//!
//! Reads `Cargo.toml`, emits `CARGO_PKG_VERSION` from the manifest's own
//! version, and runs `tonic_prost_build` over `Proto/Air.proto` into
//! `Source/Vine/Generated`, server and client both.
//!
//! ## What it refuses
//!
//! - A silent manifest: an unreadable or unparsable `Cargo.toml` panics with
//!   the reason, because a binary carrying no version is worse than a failed
//!   build.
//! - A stale generated surface: the rerun trigger names the proto, so a changed
//!   service definition regenerates rather than compiling against the old one.
//!
//! Implementation detail: `Manifest` and `Package` are the deserialisation
//! shapes `main` alone reads, so they live here rather than at their own
//! addresses.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	println!("cargo:rerun-if-changed=Cargo.toml");

	println!(
		"cargo:rustc-env=CARGO_PKG_VERSION={}",
		toml::from_str::<Manifest>(
			&std::fs::read_to_string("Cargo.toml").expect("Cannot Cargo.toml.")
		)
		.expect("Cannot toml.")
		.package
		.version
	);

	println!("cargo:rerun-if-changed=Proto/Air.proto");

	// The generated bindings live in the source tree, so a copy that goes
	// missing is invisible to Cargo's fingerprint: without this trigger the
	// script is considered up to date and the crate fails on a module that
	// nothing regenerates. Naming the output makes deletion self-healing.
	println!("cargo:rerun-if-changed=Source/Vine/Generated/air.rs");

	tonic_prost_build::configure()
		.build_server(true)
		.build_client(true)
		.out_dir("Source/Vine/Generated")
		.compile_well_known_types(true)
		.compile_protos(&["Proto/Air.proto"], &["Proto"])?;

	Ok(())
}
