//! # LibraryAir::Boundary::Scan: boundary text and manifest scanners
//!
//! ## Contract
//!
//! - `Scan_Text`, `Deps_Of` and `Facades_Of`: the three scanners delegated to
//!   `Common::Boundary` that the shared `Common::Boundary_Tests!` macro calls
//!   through `Boundary::Scan::{Scan_Text, Deps_Of, Facades_Of}::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its scan.

pub mod Scan_Text;

pub mod Deps_Of;

pub mod Facades_Of;
