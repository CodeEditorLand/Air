//! # LibraryAir::Boundary::Scan::Deps_Of: forbidden dependency names declared in a Cargo manifest

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Fn(Manifest: &str) -> Vec<String> { Common::Boundary::Deps_Of(Manifest) }

use std::path::Path;
