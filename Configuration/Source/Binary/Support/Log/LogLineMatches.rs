//! # LibraryAir::Binary::Log::LogLineMatches: whether a log line passes the optional filter and service substrings

/// Whether a log line passes the optional filter and service substrings.
pub(crate) fn Fn(
	Line: &str,

	PatternFilter: Option<&str>,

	ServiceFilter: Option<&str>,
) -> bool {
	let Lower = Line.to_ascii_lowercase();

	if let Some(Pattern) = PatternFilter {
		if !Lower.contains(Pattern.to_ascii_lowercase().as_str()) {
			return false;
		}
	}

	if let Some(Service) = ServiceFilter {
		if !Lower.contains(Service.to_ascii_lowercase().as_str()) {
			return false;
		}
	}

	true
}

use crate::*;
