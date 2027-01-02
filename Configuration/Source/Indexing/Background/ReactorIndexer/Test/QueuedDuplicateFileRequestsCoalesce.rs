//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::QueuedDuplicateFileRequestsCoalesce: two queued IndexFile commands for the same path coalesce onto one admitted operation

/// Two queued `IndexFile` commands for the same path in one actor batch
/// coalesce onto a single admitted operation.
#[tokio::test]
async fn Fn() {
	let Dir = tempfile::tempdir().expect("create temp dir");

	let A = Dir.path().join("a.rs");

	std::fs::write(&A, "fn alpha() {}").expect("write a.rs");

	let Context = Test_Context(Dir.path(), false).await;

	let Handle = Start(Test_Options(), Context.clone(), |_| {});

	let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

	assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

	let (First_Tx, First_Rx) = oneshot::channel();

	let (Second_Tx, Second_Rx) = oneshot::channel();

	Handle
		.Inner
		.Actor
		.try_send(Command::IndexFile { Path: A.clone(), Reply: First_Tx })
		.expect("enqueue first");

	Handle
		.Inner
		.Actor
		.try_send(Command::IndexFile { Path: A.clone(), Reply: Second_Tx })
		.expect("enqueue second");

	let First = First_Rx.await.expect("first reply").expect("first ok");

	let Second = Second_Rx.await.expect("second reply").expect("second ok");

	assert_eq!(First.Files_Indexed, 1);

	assert_eq!(Second.Files_Indexed, 1);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Submitted, 1);

	assert_eq!(View.Counters.Coalesced, 1);

	assert_eq!(View.Counters.Completed, 1);
}

use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Entry::Start::Fn as Start,
	Protocol::Command::Enum as Command,
	Test::Support::{
		Context::Fn as Test_Context,
		Options::Fn as Test_Options,
	},
	View::Index_Settings::Struct as Index_Settings,
};
