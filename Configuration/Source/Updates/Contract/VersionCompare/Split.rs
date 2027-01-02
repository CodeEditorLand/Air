//! # LibraryAir::Updates::Contract::VersionCompare::Split: split a version into its numeric core and optional pre-release suffix

/// Split a version into its numeric core and optional pre-release suffix.
pub fn Fn(Text: &str) -> (&str, Option<&str>) {
	match Text.find('-') {
		Some(At) => (&Text[..At], Some(&Text[At + 1..])),

		None => (Text, None),
	}
}
