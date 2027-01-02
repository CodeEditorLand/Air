//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersionManager: tracks the current host API version and a set of compatible peer versions

pub mod New;

pub mod Current;

pub mod IsCompatible;

pub mod RegisterCompatible;

pub mod ImplDefault;

/// Tracks the current host API version and a set of compatible peer versions.
pub struct APIVersionAPIVersionManager {
	/// Host version used for compatibility checks.
	CurrentVersion: APIVersion,

	/// Versions accepted by `RegisterCompatible`; no accessor exposes them.
	CompatibleVersions: Vec<APIVersion>,
}

use serde::{Deserialize, Serialize};

use crate::{
	Plugins::Runtime::APIVersion::APIVersion::APIVersionAPIVersion as APIVersion,
	Result,
};
