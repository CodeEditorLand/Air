//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::PendingChangesAreBoundedAndDrainFlushes: pending changes are bounded per path and Drain flushes them immediately

/// The pending change map is bounded per path; `Drain` flushes it
/// immediately regardless of the debounce cutoff and awaits the report.
#[tokio::test]
async fn Fn() {
	let Dir = tempfile::tempdir().expect("create temp dir");

	let One = Dir.path().join("one.rs");

	let Two = Dir.path().join("two.rs");

	let Three = Dir.path().join("three.rs");

	std::fs::write(&One, "fn one() {}").expect("write one.rs");

	std::fs::write(&Two, "fn two() {}").expect("write two.rs");

	let Context = Test_Context(Dir.path(), false).await;

	let Handle = Start(
		Options {
			Capacity: 8,

			Completion_Capacity: 8,

			Max_In_Flight: 2,

			Timeout: Duration::from_secs(10),

			Ledger: 8,

			Debounce: Duration::from_secs(60),

			Max_Pending: 2,
		},
		Context.clone(),
		|_| {},
	);

	let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

	assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

	for Path in [One.clone(), Two.clone(), Three.clone()] {
		Handle
			.Inner
			.Actor
			.send(Command::Observe {
				Changes: vec![Observation {
					Path,

					Change: FileChangeType::Created,
				}],
			})
			.await
			.expect("enqueue observation");
	}

	// An observation for an already-pending path updates it in place and
	// never consumes a new slot.
	Handle
		.Inner
		.Actor
		.send(Command::Observe {
			Changes: vec![Observation {
				Path: One.clone(),

				Change: FileChangeType::Modified,
			}],
		})
		.await
		.expect("enqueue update");

	Wait_Until(|| Handle.Snapshot().Pending_Changes == 2).await;

	let Pending = Handle.Snapshot();

	assert_eq!(Pending.Pending_Changes, 2);

	assert_eq!(Pending.Counters.Dropped_Changes, 1);

	let Drained = Handle.Drain().await.expect("drain pending changes");

	assert_eq!(Drained.Kind, Job_Kind::Batch);

	assert_eq!(Drained.Files_Indexed, 2);

	assert_eq!(Drained.Files_Removed, 0);

	assert_eq!(Drained.Failures, 0);

	let After = Handle.Snapshot();

	assert_eq!(After.Pending_Changes, 0);

	assert_eq!(After.Counters.Files_Indexed, 2);

	assert_eq!(After.Counters.Completed, 1);

	assert!(Context.file_index.read().await.Body.files.contains_key(&One));

	assert!(Context.file_index.read().await.Body.files.contains_key(&Two));

	// Draining an empty pending map replies with an empty batch report.
	let Empty = Handle.Drain().await.expect("drain empty");

	assert_eq!(Empty.Kind, Job_Kind::Batch);

	assert_eq!(Empty.Files_Indexed, 0);
}

use std::time::Duration;

use crate::Indexing::{
	Background::ReactorIndexer::{
		Entry::Start::Fn as Start,
		Protocol::{
			Command::Enum as Command,
			Observation::Struct as Observation,
		},
		Test::Support::{
			Context::Fn as Test_Context,
			Wait_Until::Fn as Wait_Until,
		},
		View::{
			Index_Settings::Struct as Index_Settings,
			Options::Struct as Options,
		},
		Vocabulary::Job_Kind::Enum as Job_Kind,
	},
	Watch::Handle::FileChangeType::HandleFileChangeType as FileChangeType,
};
