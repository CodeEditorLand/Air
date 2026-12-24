impl Struct {
	/// Evict entries beyond `max_versions`, returning them oldest-first.
	pub(in crate::Updates) fn EnforceLimit(&mut self) -> Vec<RollbackState> {
		let mut Evicted = Vec::new();

		while self.versions.len() > self.max_versions {
			match self.versions.pop() {
				Some(old_backup) => Evicted.push(old_backup),

				None => break,
			}
		}

		Evicted
	}
}

use serde::{Deserialize, Serialize};
use crate::Updates::Lifecycle::RollbackState::Struct as RollbackState;
use crate::Updates::Lifecycle::RollbackHistory::Struct;
