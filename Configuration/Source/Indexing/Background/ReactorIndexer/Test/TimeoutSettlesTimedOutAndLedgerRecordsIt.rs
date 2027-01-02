//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::TimeoutSettlesTimedOutAndLedgerRecordsIt: a zero total deadline settles TimedOut, replies with the deadline message and never touches the index

/// A zero total deadline settles `TimedOut`, replies with the deadline
/// message and never touches the index.
#[tokio::test]
async fn Fn() {
	let Dir = tempfile::tempdir().expect("create temp dir");

	let A = Dir.path().join("a.rs");

	std::fs::write(&A, "fn alpha() {}").expect("write a.rs");

	let Context = Test_Context(Dir.path(), false).await;

	let Handle = Start(
		Options {
			Capacity: 8,

			Completion_Capacity: 8,

			Max_In_Flight: 2,

			Timeout: Duration::ZERO,

			Ledger: 8,

			Debounce: Duration::from_millis(20),

			Max_Pending: 16,
		},
		Context.clone(),
		|_| {},
	);

	let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

	assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

	let Refused = Handle
		.IndexFile(A.clone())
		.await
		.expect_err("zero deadline must time out");

	assert!(Refused.contains("deadline"), "{Refused}");

	Wait_Until(|| Handle.Snapshot().Counters.Timed_Out >= 1).await;

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Timed_Out, 1);

	assert_eq!(View.Counters.Completed, 0);

	assert_eq!(View.In_Flight, 0);

	assert!(
		View.Ledger.iter().any(|Row| Row.Kind == Record_Kind::Timed_Out)
	);

	assert!(!Context.file_index.read().await.Body.files.contains_key(&A));
}

use std::time::Duration;

use crate::Indexing::Background::ReactorIndexer::{
	Entry::Start::Fn as Start,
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
