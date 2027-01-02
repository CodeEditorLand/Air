//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersion: semver-style API version

pub mod Current;

pub mod Parse;

pub mod IsCompatible;

/// Semver-style API version.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct APIVersionAPIVersion {
	/// Major version.
	pub major: u32,

	/// Minor version.
	pub minor: u32,

	/// Patch version.
	pub patch: u32,

	/// Optional pre-release tag; ignored by `IsCompatible`.
	pub PreRelease: Option<String>,
}

use serde::{Deserialize, Serialize};

use crate::Result;
