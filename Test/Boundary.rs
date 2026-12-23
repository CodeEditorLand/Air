//! # LibraryAir::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Common::Boundary_Tests!(Air)`: the shared boundary gate tests from
//!   `Common::Boundary` (`Scan_Text`, `Deps_Of`, `Facades_Of`, `Report`,
//!   `Check`).
//! - `MUST` the live Air tree have no forbidden references, research files,
//!   forbidden dependencies, local ledgers or facades, `Silent == 0`,
//!   `Plane_Declared`, and `Check` passes with the exact counts.
//! - `Wave13_Update_Signature_Fails_Closed`: `Updates/UpdateManager.rs` keeps
//!   the `LAND_UPDATE_PUBLIC_KEY` base64 Ed25519 verifier: a signed package
//!   fails closed when the key is unset, an invalid key/signature is refused,
//!   and download, apply and `VerifyUpdate` all call `VerifySignature`.
//! - `Wave14_Panic_Paths_Stay_Contained`: the panic-prone Air paths stay
//!   contained: `Timeout`/`TraceGenerator` wrap fallible calls in
//!   `catch_unwind`, `MetricsCollector.ValidateAggregation` logs a poisoned
//!   aggregator lock and returns `Ok(())`, and `Binary`'s metrics export is
//!   wrapped in `catch_unwind` with a `# ERROR:` line.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Air has no generated tree, so the gate does not read Water ledgers.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

Common::Boundary_Tests!(Air);

#[test]
fn Wave13_Update_Signature_Fails_Closed() {
	let Source = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Configuration/Source/Updates/UpdateManager.rs"
	))
	.expect("read UpdateManager.rs");

	for Marker in [
		"async fn VerifySignature(",
		"LAND_UPDATE_PUBLIC_KEY",
		"refusing to verify a signed update",
		"LAND_UPDATE_PUBLIC_KEY is not set; update signature",
		"Invalid LAND_UPDATE_PUBLIC_KEY (base64)",
		"Invalid update signature encoding",
		"ring::signature::UnparsedPublicKey::new",
		"&ring::signature::ED25519",
		"Update signature did not verify for {:?}",
		"self.VerifySignature(&temp_path, signature).await?",
		"self.VerifySignature(&file_path, signature).await?",
		"self.VerifySignature(&path, signature).await?",
	] {
		assert!(
			Source.contains(Marker),
			"UpdateManager.rs: missing source marker {Marker:?}"
		);
	}
}

#[test]
fn Wave14_Panic_Paths_Stay_Contained() {
	let Timeout = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Configuration/Source/Resilience/Timeout.rs"
	))
	.expect("read Timeout.rs");

	for Marker in [
		"std::panic::catch_unwind(|| self.remaining()).unwrap_or_else(|e| {",
		"\"error: [TimeoutManager] Panic in Remaining: {:?}\",",
	] {
		assert!(
			Timeout.contains(Marker),
			"Timeout.rs: missing source marker {Marker:?}"
		);
	}

	let Trace = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Configuration/Source/Tracing/TraceGenerator.rs"
	))
	.expect("read TraceGenerator.rs");

	for Marker in [
		"std::panic::catch_unwind(|| uuid::Uuid::new_v4().to_string())",
		"error: [Tracing] Panic in GenerateTraceID, using \\",
	] {
		assert!(
			Trace.contains(Marker),
			"TraceGenerator.rs: missing source marker {Marker:?}"
		);
	}

	let Metrics = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Configuration/Source/Metrics/MetricsCollector.rs"
	))
	.expect("read MetricsCollector.rs");

	for Marker in [
		"match self.aggregator.lock() {",
		"Failed to acquire aggregation validator \\",
		"Ok(())",
	] {
		assert!(
			Metrics.contains(Marker),
			"MetricsCollector.rs: missing source marker {Marker:?}"
		);
	}

	let Binary = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Configuration/Source/Binary.rs"
	))
	.expect("read Binary.rs");

	for Marker in [
		"std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {",
		"format!(\"# ERROR: Metrics export too large (max: 10MB)\\n\")",
	] {
		assert!(
			Binary.contains(Marker),
			"Binary.rs: missing source marker {Marker:?}"
		);
	}
}
