use std::path::Path;
use crate::Boundary::Summary::Type as Summary;

/// Builds the boundary report for `AirRoot`.
pub fn Fn(AirRoot:&Path) -> Result<Summary, String> {
	Common::Boundary::Report_With(AirRoot, true)
}
