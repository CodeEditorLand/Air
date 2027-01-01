//! # LibraryAir::Updates::Lifecycle::RollbackHistory: bounded rollback list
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

pub mod Record;

pub mod EnforceLimit;

/// Rollback history for automatic and manual rollback.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::Updates) struct LifecycleRollbackHistory {
	/// Previous versions available for rollback.
	pub(in crate::Updates) versions: Vec<RollbackState>,

	/// Maximum number of versions to keep.
	pub(in crate::Updates) max_versions: usize,
}

#[cfg(test)]
mod tests {
	fn State(version: &str) -> RollbackState {
		RollbackState {
			version: version.to_string(),

			backup_path: std::path::PathBuf::from(format!("/tmp/{}", version)),

			timestamp: chrono::Utc::now(),

			checksum: String::new(),
		}
	}

	#[test]
	fn record_keeps_newest_first_and_evicts_oldest() {
		let mut history =
			RollbackHistory { versions: Vec::new(), max_versions: 2 };

		assert!(history.Record(State("1.0.0")).is_empty());

		assert!(history.Record(State("1.1.0")).is_empty());

		let evicted = history.Record(State("1.2.0"));

		assert_eq!(evicted.len(), 1);

		assert_eq!(evicted[0].version, "1.0.0");

		let versions: Vec<&str> = history
			.versions
			.iter()
			.map(|entry| entry.version.as_str())
			.collect();

		assert_eq!(versions, vec!["1.2.0", "1.1.0"]);
	}

	#[test]
	fn enforce_limit_is_idempotent_and_honours_zero() {
		let mut history = RollbackHistory {
			versions: vec![State("2.0.0"), State("1.0.0")],

			max_versions: 5,
		};

		assert!(history.EnforceLimit().is_empty());

		assert_eq!(history.versions.len(), 2);

		history.max_versions = 0;

		assert_eq!(history.EnforceLimit().len(), 2);

		assert!(history.versions.is_empty());
	}

	use super::{LifecycleRollbackHistory as RollbackHistory, *};
}

use serde::{Deserialize, Serialize};

use crate::Updates::Lifecycle::RollbackState::LifecycleRollbackState as RollbackState;
