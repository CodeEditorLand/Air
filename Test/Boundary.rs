//! # LibraryAir::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Common::Boundary_Tests!(Air)`: the shared boundary gate tests from
//!   `Common::Boundary` (`Scan::{Scan_Text, Deps_Of, Facades_Of}`, `Report`,
//!   `Check`).
//! - `MUST` the live Air tree have no forbidden references, research files,
//!   forbidden dependencies, local ledgers or facades, `Silent == 0`,
//!   `Plane_Declared`, and `Check` passes with the exact counts.
//! - `Update_Signature_Fails_Closed`: the shared
//!   `Common::Domain::UpdateSignature::Verify::Fn` keeps the
//!   `LAND_UPDATE_PUBLIC_KEY` base64 Ed25519 verifier, Air's
//!   `Updates/UpdateManager/Methods/Verify/VerifySignature.rs` delegates to it,
//!   and download, apply and `VerifyUpdate` all call `VerifySignature` and
//!   `VerifyPlatformSignature` (platform code signature through
//!   `Common::Domain::PlatformSignature::Verify::Fn`).
//! - `Panic_Paths_Stay_Contained`: the panic-prone Air paths stay contained:
//!   `Timeout`/`TraceGenerator` wrap fallible calls in `catch_unwind`,
//!   `MetricsCollector.ValidateAggregation` logs a poisoned aggregator lock and
//!   returns `Ok(())`, and `Binary`'s metrics export is wrapped in
//!   `catch_unwind` with a `# ERROR:` line.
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

#[path = "Boundary/UpdateSignatureFailsClosed.rs"]
mod UpdateSignatureFailsClosed;

#[path = "Boundary/PanicPathsStayContained.rs"]
mod PanicPathsStayContained;

use LibraryAir as Air;
