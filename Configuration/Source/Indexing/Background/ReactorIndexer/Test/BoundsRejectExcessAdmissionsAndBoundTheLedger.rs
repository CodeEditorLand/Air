//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::BoundsRejectExcessAdmissionsAndBoundTheLedger: one permit admits the first queued request, refuses the excess and keeps only the newest ledger row

/// One permit admits the first queued request and refuses the excess with
/// `at capacity`; the ledger keeps only its newest row.
#[tokio::test]
async fn Fn() {
	let Dir = tempfile::tempdir().expect("create temp dir");

	let A = Dir.path().join("a.rs");

	let B = Dir.path().join("b.rs");

	let C = Dir.path().join("c.rs");

	std::fs::write(&A, "fn alpha() {}").expect("write a.rs");

	std::fs::write(&B, "fn beta() {}").expect("write b.rs");

	std::fs::write(&C, "fn gamma() {}").expect("write c.rs");

	let Context = Test_Context(Dir.path(), false).await;

	let Handle = Start(
		Options {
			Capacity: 4,

			Completion_Capacity: 4,

			Max_In_Flight: 1,

			Timeout: Duration::from_secs(10),

			Ledger: 1,

			Debounce: Duration::from_millis(20),

			Max_Pending: 2,
		},
		Context.clone(),
		|_| {},
	);

	let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

	assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

	let (One_Tx, One_Rx) = oneshot::channel();

	let (Two_Tx, Two_Rx) = oneshot::channel();

	let (Three_Tx, Three_Rx) = oneshot::channel();

	Handle
		.Inner
		.Actor
		.try_send(Command::IndexFile { Path: A.clone(), Reply: One_Tx })
		.expect("enqueue one");

	Handle
		.Inner
		.Actor
		.try_send(Command::IndexFile { Path: B.clone(), Reply: Two_Tx })
		.expect("enqueue two");

	Handle
		.Inner
		.Actor
		.try_send(Command::IndexFile { Path: C.clone(), Reply: Three_Tx })
		.expect("enqueue three");

	One_Rx.await.expect("one reply").expect("first request admitted");

	let Two = Two_Rx
		.await
		.expect("two reply")
		.expect_err("second request must be refused at capacity");

	let Three = Three_Rx
		.await
		.expect("three reply")
		.expect_err("third request must be refused at capacity");

	assert!(Two.contains("at capacity"), "{Two}");

	assert!(Three.contains("at capacity"), "{Three}");

	let After_Burst = Handle.Snapshot();

	assert_eq!(After_Burst.Counters.Submitted, 1);

	assert_eq!(After_Burst.Counters.Rejected, 2);

	Wait_Until(|| Handle.Snapshot().Counters.Completed >= 1).await;

	assert_eq!(
		Handle
			.IndexFile(B.clone())
			.await
			.expect("second request")
			.Files_Indexed,
		1
	);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Submitted, 2);

	assert_eq!(View.Counters.Completed, 2);

	assert_eq!(View.Counters.Rejected, 2);

	assert_eq!(View.Max_In_Flight, 1);

	assert_eq!(View.Ledger.len(), 1);

	assert!(View.Ledger_Dropped >= 1);

	assert_eq!(View.Ledger[0].Kind, Record_Kind::Completed);
}

use std::time::Duration;

use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Entry::Start::Fn as Start,
	Protocol::Command::Enum as Command,
	Test::Support::{
		Context::Fn as Test_Context,
		Wait_Until::Fn as Wait_Until,
	},
	View::{
		Index_Settings::Struct as Index_Settings,
		Options::Struct as Options,
	},
	Vocabulary::Record_Kind::Enum as Record_Kind,
};
