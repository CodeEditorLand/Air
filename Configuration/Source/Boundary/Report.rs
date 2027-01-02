//! # LibraryAir::Boundary::Report: builds the boundary report for `AirRoot`

/// Builds the boundary report for `AirRoot`.
pub fn Fn(AirRoot: &Path) -> Result<Summary, String> {
	Common::Boundary::Report_With(AirRoot, true)
}

use std::path::Path;

use crate::Boundary::Summary::BoundarySummaryType as Summary;
