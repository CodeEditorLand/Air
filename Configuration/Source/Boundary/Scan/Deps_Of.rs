use std::path::Path;

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Fn(Manifest:&str) -> Vec<String> {
	Common::Boundary::Deps_Of(Manifest)
}
