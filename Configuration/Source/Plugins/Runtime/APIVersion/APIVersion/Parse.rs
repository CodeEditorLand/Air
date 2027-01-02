//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersion::Parse: parse from `"major.minor.patch"` or `"major.minor.patch.pre"`

impl APIVersionAPIVersion {
	/// Parse from `"major.minor.patch"` or `"major.minor.patch.pre"`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when there are fewer than three
	/// dot-separated parts or when major, minor or patch is not a `u32`.
	pub fn parse(version: &str) -> Result<Self> {
		let parts: Vec<&str> = version.split('.').collect();

		if parts.len() < 3 {
			return Err(crate::AirError::Plugin(
				"Invalid version format".to_string(),
			));
		}

		Ok(Self {
			PreRelease: parts.get(3).map(|s| s.to_string()),
			major: parts[0].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid major version".to_string())
			})?,
			minor: parts[1].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid minor version".to_string())
			})?,
			patch: parts[2].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid patch version".to_string())
			})?,
		})
	}
}

use serde::{Deserialize, Serialize};

use crate::{
	Plugins::Runtime::APIVersion::APIVersion::APIVersionAPIVersion,
	Result,
};
