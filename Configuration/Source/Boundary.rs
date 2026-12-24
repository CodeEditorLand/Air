//! # LibraryAir::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - Delegates every rule to `Common::Boundary`: `FORBIDDEN_TOKENS`,
//!   `FORBIDDEN_DEPS`, `Summary`, `Scan::{Scan_Text, Deps_Of, Facades_Of}`,
//!   `Report` and `Check`.
//! - `Report(AirRoot)` scans the Air tree with the silent-null scan enabled;
//!   `Check(AirRoot)` refuses as `air_boundary refused: <detail>`.
//! - Exposes the `Boundary::{Check::Fn, Report::Fn, Scan::{Scan_Text::Fn,
//!   Deps_Of::Fn, Facades_Of::Fn}}` shape required by
//!   `Common::Boundary_Tests!` and `Common::Boundary_Helper_Tests!`.
//! - `MUST NOT` read a source key to decide.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Air has no generated tree; the gate does not read Water ledgers.

use std::path::Path;

pub mod Summary;

pub mod FORBIDDENTOKENS;

pub mod FORBIDDENDEPS;

pub mod Scan;

pub mod Report;

pub mod Check;
