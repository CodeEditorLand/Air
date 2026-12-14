//! # Air build: derive the gRPC bindings from the protocol
//!
//! The `Air` service's client and server stubs are generated from
//! `Proto/Air.proto` into `OUT_DIR` on every build, and `Vine::Generated::air`
//! includes them. They are therefore a function of the protocol - not a source
//! file that can go missing, and not something to check in.
//!
//! The previous arrangement was a generated `Source/Vine/Generated/air.rs` that
//! nothing regenerated: when it was removed the crate stopped compiling while
//! ten consumer modules still imported `Vine::Generated::air::...`. A build
//! script makes that state unreachable.

fn main() -> Result<(), Box<dyn std::error::Error>> {
	println!("cargo:rerun-if-changed=Proto/Air.proto");

	tonic_prost_build::configure()
		.build_client(true)
		.build_server(true)
		.compile_protos(&["Proto/Air.proto"], &["Proto"])?;

	Ok(())
}
