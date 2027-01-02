//! # LibraryAir::Boundary::Check: hard boundary gate: returns the exact counts when green, refuses otherwise

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Fn(AirRoot: &Path) -> Result<String, String> {
	Common::Boundary::Check_Named(AirRoot, "air", true)
}

use std::path::Path;
