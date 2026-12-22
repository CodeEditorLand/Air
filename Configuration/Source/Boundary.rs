//! # LibraryAir::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - Delegates every rule to `Common::Boundary`: `FORBIDDEN_TOKENS`,
//!   `FORBIDDEN_DEPS`, `Scan_Text`, `Deps_Of`, `Facades_Of`, `Summary`,
//!   `Report` and `Check`.
//! - `Report(AirRoot)` scans the Air tree with the silent-null scan enabled;
//!   `Check(AirRoot)` refuses as `air_boundary refused: <detail>`.
//! - `MUST NOT` read a source key to decide.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Air has no generated tree; the gate does not read Water ledgers.

use std::path::Path;

/// Product-plane boundary report.
pub type Summary = Common::Boundary::Summary;

/// Research/driver artifacts the product plane must never reference.
pub const FORBIDDEN_TOKENS:[&str; 8] = Common::Boundary::FORBIDDEN_TOKENS;

/// Research/driver crates a product Element must never depend on.
pub const FORBIDDEN_DEPS:[&str; 17] = Common::Boundary::FORBIDDEN_DEPS;

/// Line-numbered hits of a forbidden token in code lines.
pub fn Scan_Text(Text:&str) -> Vec<(usize, &'static str)> {

	Common::Boundary::Scan_Text(Text)
}

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Deps_Of(Manifest:&str) -> Vec<String> {

	Common::Boundary::Deps_Of(Manifest)
}

/// `pub use` facade lines found in product source, line-numbered.
pub fn Facades_Of(Text:&str) -> Vec<(usize, String)> {

	Common::Boundary::Facades_Of(Text)
}

/// Builds the boundary report for `AirRoot`.
pub fn Report(AirRoot:&Path) -> Result<Summary, String> {

	Common::Boundary::Report_With(AirRoot, true)
}

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Check(AirRoot:&Path) -> Result<String, String> {

	Common::Boundary::Check_Named(AirRoot, "air", true)
}
