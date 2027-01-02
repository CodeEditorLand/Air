//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersion::IsCompatible: `true` when `other` is compatible: same major and `minor >= self.minor`

impl APIVersionAPIVersion {
	/// `true` when `other` is compatible: same major, minor ≥ self.minor.
	pub fn IsCompatible(&self, other: &APIVersion) -> bool {
		self.major == other.major && other.minor >= self.minor
	}
}

use serde::{Deserialize, Serialize};

use crate::{
	Plugins::Runtime::APIVersion::APIVersion::{
		APIVersionAPIVersion,
		APIVersionAPIVersion as APIVersion,
	},
	Result,
};
