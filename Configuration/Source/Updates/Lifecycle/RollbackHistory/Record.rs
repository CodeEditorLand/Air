use serde::{Deserialize, Serialize};
use crate::Updates::Lifecycle::RollbackState::Struct as RollbackState;
use crate::Updates::Lifecycle::RollbackHistory::Struct;

impl Struct {
	/// Insert `state` as the newest entry and evict entries beyond
	/// `max_versions`, returning the evicted records oldest-first.
	pub(in crate::Updates) fn Record(&mut self, state:RollbackState) -> Vec<RollbackState> {
		self.versions.insert(0, state);

		self.EnforceLimit()
	}
}
