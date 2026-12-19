//! # Air::Build: bake the version and compile the gRPC surface
//!
//! ## What this is
//!
//! Reads `Cargo.toml`, emits `CARGO_PKG_VERSION` from the manifest's own
//! version, and runs `tonic_prost_build` over `Proto/Air.proto` into
//! `OUT_DIR`, server and client both.
//!
//! `OUT_DIR`, not `Source/`: generated code kept in the source tree is derived
//! output that every non-Cargo tool reads as source, and a `mod` declaration
//! naming it makes the crate unparseable until a build has run.
//!
//! ## What it refuses
//!
//! - A silent manifest: an unreadable or unparsable `Cargo.toml` panics with
//!   the reason, because a binary carrying no version is worse than a failed
//!   build.
//! - A stale generated surface: the rerun trigger names the proto, so a changed
//!   service definition regenerates rather than compiling against the old one.
//!
//! The manifest read is `Connective::Environment::Package_Boilerplate`, shared
//! by every Element build script.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Connective::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Connective::Environment::Package_Boilerplate(&mut Directives)?;

	Directives.Watch("Proto/Air.proto");

	Directives.Emit()?;

	// The bindings go to `OUT_DIR`, not into `Source/`. Generating into the
	// source tree was self-healing for Cargo and hostile to everything else:
	// the tree held derived output, `cargo fmt` failed because `Source/Vine/
	// Generated.rs` declared a module whose file only exists after a build, and
	// every build left the working tree dirty.
	// `rerun-if-changed=Proto/Air.proto` already covers regeneration, so no
	// trigger on the output is needed.
	tonic_prost_build::configure()
		.build_server(true)
		.build_client(true)
		.compile_well_known_types(true)
		.compile_protos(&["Proto/Air.proto"], &["Proto"])?;

	Ok(())
}
