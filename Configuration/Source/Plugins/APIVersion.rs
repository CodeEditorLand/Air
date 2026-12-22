//! # LibraryAir::Plugins::APIVersion: plugin API version compatibility
//!
//! ## Contract
//!
//! - `APIVersion { major, minor, patch, PreRelease }`: semver-style version;
//!   `current()` returns `1.0.0` with no pre-release tag.
//! - `APIVersion::parse(<Version>) -> Result<Self>`: parses `major.minor.patch`
//!   or `major.minor.patch.pre`; refuses fewer than three dot-separated parts
//!   or a non-numeric component with `AirError::Plugin` (mechanism: `Result`).
//! - `APIVersion::IsCompatible(&self, <Other>) -> bool`: `true` when the majors
//!   match and `<Other>.minor >= self.minor`.
//! - `APIVersionManager { CurrentVersion, CompatibleVersions }`: starts at
//!   `APIVersion::current()` with that version recorded as compatible;
//!   `RegisterCompatible(<Version>)` records a version only when it passes
//!   `IsCompatible` and is not already recorded.
//! - `MUST` ignore `patch` and `PreRelease` in the compatibility check
//!   (mechanism: `IsCompatible` reads only `major` and `minor`).
//!
//! ## Limits
//!
//! - `APIVersionManager::IsCompatible` consults only `CurrentVersion`;
//!   `CompatibleVersions` is never read for a compatibility answer.
//! - `RegisterCompatible` silently ignores an incompatible or duplicate version
//!   and returns no error.
//! - `parse` ignores dot-separated parts after the fourth.
//! - `CompatibleVersions` is private and has no accessor.

use serde::{Deserialize, Serialize};

use crate::Result;

/// Semver-style API version.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct APIVersion {

	/// Major version.
	pub major:u32,

	/// Minor version.
	pub minor:u32,

	/// Patch version.
	pub patch:u32,

	/// Optional pre-release tag; ignored by `IsCompatible`.
	pub PreRelease:Option<String>,
}

impl APIVersion {

	/// The current host API version: `1.0.0` with no pre-release tag.
	pub fn current() -> Self {
		Self { PreRelease:None, major:1, minor:0, patch:0 }
	}

	/// Parse from `"major.minor.patch"` or `"major.minor.patch.pre"`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when there are fewer than three
	/// dot-separated parts or when major, minor or patch is not a `u32`.
	pub fn parse(version:&str) -> Result<Self> {
		let parts:Vec<&str> = version.split('.').collect();

		if parts.len() < 3 {
			return Err(crate::AirError::Plugin(
				"Invalid version format".to_string(),
			));
		}

		Ok(Self {
			PreRelease:parts.get(3).map(|s| s.to_string()),
			major:parts[0].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid major version".to_string())
			})?,
			minor:parts[1].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid minor version".to_string())
			})?,
			patch:parts[2].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid patch version".to_string())
			})?,
		})
	}

	/// `true` when `other` is compatible: same major, minor ≥ self.minor.
	pub fn IsCompatible(&self, other:&APIVersion) -> bool {
		self.major == other.major && other.minor >= self.minor
	}
}

/// Tracks the current host API version and a set of compatible peer versions.
pub struct APIVersionManager {

	/// Host version used for compatibility checks.
	CurrentVersion:APIVersion,

	/// Versions accepted by `RegisterCompatible`; no accessor exposes them.
	CompatibleVersions:Vec<APIVersion>,
}

impl APIVersionManager {

	/// Create a manager at `APIVersion::current()` with that version recorded
	/// as compatible.
	pub fn new() -> Self {
		let current = APIVersion::current();

		Self {
			CompatibleVersions:vec![current.clone()],

			CurrentVersion:current,
		}
	}

	/// The host version used for compatibility checks.
	pub fn current(&self) -> &APIVersion { &self.CurrentVersion }

	/// `true` when `version` is compatible with the host version.
	pub fn IsCompatible(&self, version:&APIVersion) -> bool {
		self.CurrentVersion.IsCompatible(version)
	}

	/// Record `version` as compatible when it passes `IsCompatible` and is not
	/// already recorded; an incompatible or duplicate version is ignored.
	pub fn RegisterCompatible(&mut self, version:APIVersion) {
		if self.IsCompatible(&version)

			&& !self.CompatibleVersions.contains(&version)

		{
			self.CompatibleVersions.push(version);
		}
	}
}

impl Default for APIVersionManager {

	fn default() -> Self { Self::new() }
}
