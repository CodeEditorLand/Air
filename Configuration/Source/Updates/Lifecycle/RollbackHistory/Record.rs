//! # LibraryAir::Updates::Lifecycle::RollbackHistory::Record: insert `state` as the newest entry and evict entries beyond `max_versions`, returning the evicted records oldest-first

impl LifecycleRollbackHistory {
	/// Insert `state` as the newest entry and evict entries beyond
	/// `max_versions`, returning the evicted records oldest-first.
	pub(in crate::Updates) fn Record(
		&mut self,

		state: RollbackState,
	) -> Vec<RollbackState> {
		self.versions.insert(0, state);

		self.EnforceLimit()
	}
}

use serde::{Deserialize, Serialize};

use crate::Updates::Lifecycle::{
	RollbackHistory::LifecycleRollbackHistory,
	RollbackState::LifecycleRollbackState as RollbackState,
};
