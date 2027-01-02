//! # LibraryAir::Updates::Contract::VersionCompare::Version: strip `+build` metadata and return the version text

/// Strip `+build` metadata and return the version text.
pub fn Fn(Text: &str) -> &str {
	match Text.find('+') {
		Some(At) => &Text[..At],

		None => Text,
	}
}
