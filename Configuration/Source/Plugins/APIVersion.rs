//! # Air::Plugins::APIVersion: plugin API version compatibility
//!
//! ## What this is
//!
//! A semver triple with optional pre-release tag; compatibility follows the
//! semver major rule (same major and minor ≥ host). `APIVersionManager`
//! tracks the host version (1.0.0) and explicitly registered compatible
//! versions.
//!
//! ## What it refuses
//!
//! - A plugin on a different major or older minor: reported incompatible.

use serde::{Deserialize, Serialize};

use crate::Result;

/// Semver-style API version.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct APIVersion {
	pub major:u32,

	pub minor:u32,

	pub patch:u32,

	pub PreRelease:Option<String>,
}

impl APIVersion {
	/// The current host API version.
	pub fn current() -> Self {
		Self { major:1, minor:0, patch:0, PreRelease:None }
	}

	/// Parse from `"major.minor.patch"` or `"major.minor.patch.pre"`.
	pub fn parse(version:&str) -> Result<Self> {
		let parts:Vec<&str> = version.split('.').collect();

		if parts.len() < 3 {
			return Err(crate::AirError::Plugin(
				"Invalid version format".to_string(),
			));
		}

		Ok(Self {
			major:parts[0].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid major version".to_string())
			})?,
			minor:parts[1].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid minor version".to_string())
			})?,
			patch:parts[2].parse().map_err(|_| {
				crate::AirError::Plugin("Invalid patch version".to_string())
			})?,
			PreRelease:parts.get(3).map(|s| s.to_string()),
		})
	}

	/// `true` when `other` is compatible: same major, minor ≥ self.minor.
	pub fn IsCompatible(&self, other:&APIVersion) -> bool {
		self.major == other.major && other.minor >= self.minor
	}
}

/// Tracks the current host API version and a set of compatible peer versions.
pub struct APIVersionManager {
	CurrentVersion:APIVersion,

	CompatibleVersions:Vec<APIVersion>,
}

impl APIVersionManager {
	pub fn new() -> Self {
		let current = APIVersion::current();

		Self {
			CompatibleVersions:vec![current.clone()],

			CurrentVersion:current,
		}
	}

	pub fn current(&self) -> &APIVersion { &self.CurrentVersion }

	pub fn IsCompatible(&self, version:&APIVersion) -> bool {
		self.CurrentVersion.IsCompatible(version)
	}

	/// Register `version` as compatible if it passes the compatibility check.
	pub fn register_compatible(&mut self, version:APIVersion) {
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
