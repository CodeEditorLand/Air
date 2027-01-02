//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::RestartRejectsLateCompletionFromPreviousGeneration: a late first-generation completion is stale and the third generation's watcher is installed

/// `Start`/`Stop`/`Start` queued in one batch: the first generation's late
/// completion is stale, the third generation's watcher is installed.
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

	let (First_Tx, First_Rx) = oneshot::channel();

	let (Stop_Tx, Stop_Rx) = oneshot::channel();

	let (Second_Tx, Second_Rx) = oneshot::channel();

	Handle
		.Inner
		.Actor
		.try_send(Command::Start {
			Settings: Settings.clone(),
			Reply: First_Tx,
		})
		.expect("enqueue first start");

	Handle
		.Inner
		.Actor
		.try_send(Command::Stop { Reply: Stop_Tx })
		.expect("enqueue stop");

	Handle
		.Inner
		.Actor
		.try_send(Command::Start { Settings, Reply: Second_Tx })
		.expect("enqueue second start");

	assert_eq!(
		First_Rx.await.expect("first start reply").expect("first start ok"),
		1
	);

	let Stopped = Stop_Rx.await.expect("stop reply");

	assert_eq!(Stopped.Generation, 2);

	assert_eq!(Stopped.Cancelled, 1);

	assert_eq!(
		Second_Rx
			.await
			.expect("second start reply")
			.expect("second start ok"),
		3
	);

	Wait_Until(|| {
		let View = Handle.Snapshot();

		View.Watcher_Running && View.Counters.Stale >= 1
	})
	.await;

	let View = Handle.Snapshot();

	assert!(View.Running);

	assert_eq!(View.Generation, 3);

	assert_eq!(View.In_Flight, 0);

	assert!(View.Counters.Submitted >= 2);

	assert_eq!(View.Counters.Invalidated, 1);

	assert_eq!(View.Counters.Stale, 1);

	assert!(View.Counters.Completed >= 1);

	assert!(View.Watcher_Running);

	assert_eq!(View.Counters.Restarts, 1);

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
