pub mod New;

pub mod Current;

pub mod IsCompatible;

pub mod RegisterCompatible;

pub mod ImplDefault;

/// Tracks the current host API version and a set of compatible peer versions.
pub struct Struct {
	/// Host version used for compatibility checks.
	CurrentVersion:APIVersion,

	/// Versions accepted by `RegisterCompatible`; no accessor exposes them.
	CompatibleVersions:Vec<APIVersion>,
}

use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
