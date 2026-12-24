impl Struct {
	/// `true` when `other` is compatible: same major, minor ≥ self.minor.
	pub fn IsCompatible(&self, other:&APIVersion) -> bool {
		self.major == other.major && other.minor >= self.minor
	}
}

use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
