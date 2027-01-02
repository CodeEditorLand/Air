//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::StopCancelsInFlightAndLateCompletionIsStale: Stop in the same batch as Start supersedes the in-flight watch job and its late completion is stale

/// A `Stop` in the same batch as `Start` supersedes the in-flight watch
/// job; its late completion is rejected as stale and never installs a
/// watcher.
#[tokio::test]
async fn Fn() {
	let Dir = tempfile::tempdir().expect("create temp dir");

	let Context = Test_Context(Dir.path(), true).await;

	let Handle = Start(Test_Options(), Context.clone(), |_| {});

	let Settings = Index_Settings::From_Context(
		&Context,
		vec![Dir.path().to_path_buf()],
	)
	.await;

	let (Start_Tx, Start_Rx) = oneshot::channel();

	let (Stop_Tx, Stop_Rx) = oneshot::channel();

	Handle
		.Inner
		.Actor
		.try_send(Command::Start { Settings, Reply: Start_Tx })
		.expect("enqueue start");

	Handle
		.Inner
		.Actor
		.try_send(Command::Stop { Reply: Stop_Tx })
		.expect("enqueue stop");

	assert_eq!(Start_Rx.await.expect("start reply").expect("start ok"), 1);

	let Stopped = Stop_Rx.await.expect("stop reply");

	assert_eq!(Stopped.Generation, 2);

	assert!(Stopped.Was_Running);

	assert_eq!(Stopped.Cancelled, 1);

	Wait_Until(|| Handle.Snapshot().Counters.Stale >= 1).await;

	let View = Handle.Snapshot();

	assert!(!View.Running);

	assert_eq!(View.Generation, 2);

	assert_eq!(View.In_Flight, 0);

	assert_eq!(View.Counters.Submitted, 1);

	assert_eq!(View.Counters.Invalidated, 1);

	assert_eq!(View.Counters.Stale, 1);

	assert_eq!(View.Counters.Completed, 0);

	assert!(!View.Watcher_Running);

	assert!(
		View.Ledger.iter().any(|Row| Row.Kind == Record_Kind::Invalidated)
	);

	assert!(View.Ledger.iter().any(|Row| Row.Kind == Record_Kind::Stale));
}

use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Entry::Start::Fn as Start,
	Protocol::Command::Enum as Command,
	Test::Support::{
		Context::Fn as Test_Context,
		Options::Fn as Test_Options,
		Wait_Until::Fn as Wait_Until,
	},
	View::Index_Settings::Struct as Index_Settings,
	Vocabulary::Record_Kind::Enum as Record_Kind,
};
