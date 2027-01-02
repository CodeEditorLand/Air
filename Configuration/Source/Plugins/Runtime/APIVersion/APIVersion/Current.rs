//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersion::Current: the current host API version: `1.0.0` with no pre-release tag

impl APIVersionAPIVersion {
	/// The current host API version: `1.0.0` with no pre-release tag.
	pub fn current() -> Self {
		Self { PreRelease: None, major: 1, minor: 0, patch: 0 }
	}
}

use serde::{Deserialize, Serialize};

use crate::{
	Plugins::Runtime::APIVersion::APIVersion::APIVersionAPIVersion,
	Result,
};
