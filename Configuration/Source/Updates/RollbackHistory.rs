//! # Air::Updates::RollbackHistory: bounded rollback list
//!
//! ## Contract
//!
//! - `RollbackHistory`: serializable list of previous-version backups
//!   (`versions`) with a `max_versions` cap.
//! - `Record(state) -> Vec<RollbackState>`: inserts `state` newest-first and
//!   enforces `max_versions`, returning the evicted entries so the caller can
//!   delete their backup directories.
//! - `EnforceLimit() -> Vec<RollbackState>`: drops entries beyond
//!   `max_versions` and returns them.
//!
//! ## Limits
//!
//! - Pruning only returns the evicted records; deleting their backup
//!   directories remains the caller's responsibility.
//! - `max_versions` is not clamped on load; a corrupted or hand-edited `0`
//!   evicts every entry on the next `Record`/`EnforceLimit`.

use serde::{Deserialize, Serialize};

use super::RollbackState::Struct as RollbackState;

/// Rollback history for automatic and manual rollback.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct RollbackHistory {
	/// Previous versions available for rollback.
	pub(super) versions:Vec<RollbackState>,

	/// Maximum number of versions to keep.
	pub(super) max_versions:usize,
}

impl RollbackHistory {
	/// Insert `state` as the newest entry and evict entries beyond
	/// `max_versions`, returning the evicted records oldest-first.
	pub(super) fn Record(&mut self, state:RollbackState) -> Vec<RollbackState> {
		self.versions.insert(0, state);

		self.EnforceLimit()
	}

	/// Evict entries beyond `max_versions`, returning them oldest-first.
	pub(super) fn EnforceLimit(&mut self) -> Vec<RollbackState> {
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

#[cfg(test)]
mod tests {
	use super::*;

	fn State(version:&str) -> RollbackState {
		RollbackState {
			version:version.to_string(),

			backup_path:std::path::PathBuf::from(format!("/tmp/{}", version)),

			timestamp:chrono::Utc::now(),

			checksum:String::new(),
		}
	}

	#[test]
	fn record_keeps_newest_first_and_evicts_oldest() {
		let mut history = RollbackHistory {
			versions:Vec::new(),
			max_versions:2,
		};

		assert!(history.Record(State("1.0.0")).is_empty());

		assert!(history.Record(State("1.1.0")).is_empty());

		let evicted = history.Record(State("1.2.0"));

		assert_eq!(evicted.len(), 1);

		assert_eq!(evicted[0].version, "1.0.0");

		let versions:Vec<&str> = history
			.versions
			.iter()
			.map(|entry| entry.version.as_str())
			.collect();

		assert_eq!(versions, vec!["1.2.0", "1.1.0"]);
	}

	#[test]
	fn enforce_limit_is_idempotent_and_honours_zero() {
		let mut history = RollbackHistory {
			versions:vec![State("2.0.0"), State("1.0.0")],
			max_versions:5,
		};

		assert!(history.EnforceLimit().is_empty());

		assert_eq!(history.versions.len(), 2);

		history.max_versions = 0;

		let evicted = history.EnforceLimit();

		assert_eq!(evicted.len(), 2);

		assert!(history.versions.is_empty());
	}
}
