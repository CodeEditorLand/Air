//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::StartStopRestartCyclesGenerations: start, duplicate-start refusal, stop, restart with a new generation and graceful shutdown

/// Start, duplicate-start refusal, stop, restart with a new generation and
/// graceful shutdown.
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

	assert_eq!(
		Handle.Start(Settings.clone()).await.expect("first start"),
		1
	);

	let Duplicate = Handle
		.Start(Settings.clone())
		.await
		.expect_err("duplicate start must be refused");

	assert!(Duplicate.contains("already running"), "{Duplicate}");

	Wait_Until(|| Handle.Snapshot().Watcher_Running).await;

	let First = Handle.Snapshot();

	assert!(First.Running);

	assert_eq!(First.Generation, 1);

	assert!(First.Enabled);

	assert!(First.Counters.Submitted >= 1);

	let Stopped = Handle.Stop().await.expect("stop");

	assert_eq!(Stopped.Generation, 2);

	assert!(Stopped.Was_Running);

	let After_Stop = Handle.Snapshot();

	assert!(!After_Stop.Running);

	assert!(!After_Stop.Watcher_Running);

	assert_eq!(After_Stop.Generation, 2);

	assert_eq!(After_Stop.In_Flight, 0);

	assert_eq!(Handle.Start(Settings).await.expect("restart"), 3);

	Wait_Until(|| Handle.Snapshot().Watcher_Running).await;

	let Restarted = Handle.Snapshot();

	assert!(Restarted.Running);

	assert_eq!(Restarted.Generation, 3);

	assert!(Restarted.Counters.Restarts >= 1);

	let Closed = Handle.Shutdown().await.expect("shutdown");

	assert!(Closed.Generation >= 4);

	let After = Handle.Snapshot();

	assert!(After.Closed);

	assert!(!After.Running);

	assert!(!After.Watcher_Running);

	assert!(
		Handle
			.IndexFile(Dir.path().join("after-shutdown.rs"))
			.await
			.is_err()
	);
}

use crate::Indexing::Background::ReactorIndexer::{
	Entry::Start::Fn as Start,
	Test::Support::{
		Context::Fn as Test_Context,
		Options::Fn as Test_Options,
		Wait_Until::Fn as Wait_Until,
	},
	View::Index_Settings::Struct as Index_Settings,
};
