#[path = "DebouncedEventHandler/New.rs"]
pub mod New;

#[path = "DebouncedEventHandler/AddChange.rs"]
pub mod AddChange;

#[path = "DebouncedEventHandler/ProcessPendingChanges.rs"]
pub mod ProcessPendingChanges;

#[path = "DebouncedEventHandler/ClearPending.rs"]
pub mod ClearPending;

#[path = "DebouncedEventHandler/PendingCount.rs"]
pub mod PendingCount;

#[path = "DebouncedEventHandler/ImplDefault.rs"]
pub mod ImplDefault;

/// Per-path change coalescer that prevents rapid successive changes from
/// causing excessive re-indexing.
///
/// The pending map, sliding deadline, bounded capacity and generation-checked
/// ticks are owned by `Hosted::Debounce::Coalescer`; this struct only merges
/// the higher-precedence change kind and counts suppressed events.
pub struct Struct {

	/// Pending changes keyed by path.
	pending_changes:
		std::sync::Mutex<Hosted::Debounce::Coalescer<PathBuf, FileChangeInfo>>,
}

/// Age after which a pending path change is ready to apply.
pub(crate) const Debounce_Cutoff:std::time::Duration =
	std::time::Duration::from_millis(500);

/// Maximum distinct pending paths; newest submissions beyond this are
/// refused as `Full` instead of growing the map without bound.
pub(crate) const Max_Pending:usize = 65_536;

#[cfg(test)]
mod Test {
	#[tokio::test]
	async fn add_change_merges_maximum_kind_and_suppressed_count() {
		let Handler = super::Struct::new();

		let Path = std::path::PathBuf::from("/repo/a.ts");

		let Kind =
			crate::Indexing::Watch::Handle::FileChangeType::Enum::Created;

		Handler.AddChange(Path.clone(), Kind);

		Handler.AddChange(
			Path.clone(),

			crate::Indexing::Watch::Handle::FileChangeType::Enum::Modified,
		);

		Handler.AddChange(Path.clone(), Kind);

		assert_eq!(Handler.PendingCount().await, 1);

		{
			let Pending = Handler.pending_changes.lock().expect("pending lock");

			let Info = Pending.Get(&Path).expect("pending change");

			assert_eq!(
				Info.change_type,

				crate::Indexing::Watch::Handle::FileChangeType::Enum::Modified
			);

			assert_eq!(Info.suppressed_count, 2);
		}

		assert_eq!(Handler.ClearPending().await, 1);

		assert_eq!(Handler.PendingCount().await, 0);
	}
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::Struct as FileIndex,
		Watch::FileChangeInfo::Struct as FileChangeInfo,
	},
	Result,
	dev_log,
};
