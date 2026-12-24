impl Struct {
	/// Create a manager at `APIVersion::current()` with that version recorded
	/// as compatible.
	pub fn new() -> Self {
		let current = APIVersion::current();

		Self {
			CompatibleVersions:vec![current.clone()],

			CurrentVersion:current,
		}
	}
}

use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
use crate::Plugins::Runtime::APIVersion::APIVersionManager::Struct;
