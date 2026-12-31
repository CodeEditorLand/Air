//! # LibraryAir::Build: bake the version and compile the gRPC surface
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: reads `Cargo.toml`
//!   through `Compositional::Environment::Manifest::Package_Boilerplate::Fn`,
//!   declares `Proto/Air.proto` as a rerun input, emits the directives, and
//!   compiles `Proto/Air.proto` into `OUT_DIR` with server and client bindings
//!   and well-known types enabled.
//! - `MUST` generate bindings into `OUT_DIR`, never into `Source/`.
//! - Refuses an unreadable or unparsable `Cargo.toml` and a failed proto
//!   compilation by propagating the error out of `main` (mechanism: `Result`,
//!   `?`).
//!
//! ## Limits
//!
//! - The manifest read and version emit are delegated to
//!   `Compositional::Environment::Manifest::Package_Boilerplate::Fn`; this file
//!   owns only the watch, emit and proto compilation.
//! - No rerun trigger is declared on the generated output; only
//!   `Proto/Air.proto` triggers regeneration.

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

/// Build script entry point: bakes the version and compiles the gRPC surface.
fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Compositional::Environment::Manifest::Package_Boilerplate::Fn(
		&mut Directives,
	)?;

	Identity::Emit::Fn(&mut Directives, &std::env::current_dir()?)?;

	Directives.Watch_Existing("Proto/Air.proto");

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

use Compositional::Build::Build::BuildBuild as Build;
