//! # LibraryAir::Updates::Lifecycle::RollbackHistory::EnforceLimit: evict entries beyond `max_versions`, returning them oldest-first

impl LifecycleRollbackHistory {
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

use crate::Updates::Lifecycle::{
	RollbackHistory::LifecycleRollbackHistory,
	RollbackState::LifecycleRollbackState as RollbackState,
};
