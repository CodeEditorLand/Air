//! # LibraryAir::Indexing::Watch::Handle::DebouncedEventHandler: per-path change coalescer that prevents rapid successive changes from causing excessive re-indexing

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
pub struct HandleDebouncedEventHandler {
	/// Pending changes keyed by path.
	pending_changes:
		std::sync::Mutex<Hosted::Debounce::Coalescer<PathBuf, FileChangeInfo>>,
}

/// Age after which a pending path change is ready to apply.
pub(crate) const Debounce_Cutoff: std::time::Duration =
	std::time::Duration::from_millis(500);

/// Maximum distinct pending paths; newest submissions beyond this are
/// refused as `Full` instead of growing the map without bound.
pub(crate) const Max_Pending: usize = 65_536;

#[cfg(test)]
mod Test {
	#[tokio::test]
	async fn add_change_merges_maximum_kind_and_suppressed_count() {
		let Handler = super::HandleDebouncedEventHandler::new();

		let Path = std::path::PathBuf::from("/repo/a.ts");

		let Kind =
			crate::Indexing::Watch::Handle::FileChangeType::HandleFileChangeType::Created;

		Handler.AddChange(Path.clone(), Kind);

		Handler.AddChange(
			Path.clone(),

			crate::Indexing::Watch::Handle::FileChangeType::HandleFileChangeType::Modified,
		);

		Handler.AddChange(Path.clone(), Kind);

		assert_eq!(Handler.PendingCount().await, 1);

		{
			let Pending = Handler.pending_changes.lock().expect("pending lock");

			let Info = Pending.Get(&Path).expect("pending change");

			assert_eq!(
				Info.Body.change_type,

				crate::Indexing::Watch::Handle::FileChangeType::HandleFileChangeType::Modified
			);

			assert_eq!(Info.Body.suppressed_count, 2);
		}

		assert_eq!(Handler.ClearPending().await, 1);

		assert_eq!(Handler.PendingCount().await, 0);
	}

	#[tokio::test]
	async fn pending_change_deadline_follows_the_injected_clock() {
		let Clock = std::sync::Arc::new(Hosted::Time::Manual_Clock::New(0));

		let Handler =
			super::HandleDebouncedEventHandler::with_clock(Clock.clone());

		let Path = std::path::PathBuf::from("/repo/a.ts");

		Handler.AddChange(
			Path.clone(),

			crate::Indexing::Watch::Handle::FileChangeType::HandleFileChangeType::Modified,
		);

		{
			let mut Pending =
				Handler.pending_changes.lock().expect("pending lock");

			let Generation = Pending.Generation();

			assert!(matches!(
				Pending.Tick(Generation),
				Hosted::Debounce::Tick_Outcome::Pending
			));

			Clock.Advance_Millis(500);

			match Pending.Tick(Generation + 1) {
				Hosted::Debounce::Tick_Outcome::Ready { Entries } => {
					assert_eq!(Entries.len(), 1);
				},

				Other => panic!("expected Ready, got {Other:?}"),
			}
		}

		assert_eq!(Handler.PendingCount().await, 0);
	}
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch::FileChangeInfo::{
			FileChangeInfoRow as FileChangeInfo,
			HandleFileChangeInfo as FileChangeInfoBody,
		},
	},
	Result,
	dev_log,
};
