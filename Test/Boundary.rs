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

use LibraryAir as Air;
