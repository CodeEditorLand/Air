//! # LibraryAir::Boundary::Scan::Scan_Text: line-numbered hits of a forbidden token in code lines

/// Line-numbered hits of a forbidden token in code lines.
pub fn Fn(Text: &str) -> Vec<(usize, &'static str)> {
	Common::Boundary::Scan_Text(Text)
}

use std::path::Path;
