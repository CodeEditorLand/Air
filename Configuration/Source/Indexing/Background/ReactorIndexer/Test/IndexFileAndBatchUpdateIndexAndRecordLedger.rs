//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::IndexFileAndBatchUpdateIndexAndRecordLedger: explicit single-file and batch jobs update the shared index and record ledger rows

/// Explicit single-file and batch jobs update the shared index and record
/// completed ledger rows and counters.
#[tokio::test]
async fn Fn() {
	let Dir = tempfile::tempdir().expect("create temp dir");

	let A = Dir.path().join("a.rs");

	let B = Dir.path().join("b.rs");

	std::fs::write(&A, "fn alpha() {}").expect("write a.rs");

	std::fs::write(&B, "fn beta() {}").expect("write b.rs");

	let Context = Test_Context(Dir.path(), false).await;

	let Handle = Start(Test_Options(), Context.clone(), |_| {});

	let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

	assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

	let Single =
		Handle.IndexFile(A.clone()).await.expect("index single file");

	assert_eq!(Single.Kind, Job_Kind::File);

	assert_eq!(Single.Files_Indexed, 1);

	assert_eq!(Single.Generation, 1);

	assert!(Context.file_index.read().await.Body.files.contains_key(&A));

	let Batch = Handle
		.IndexBatch(vec![A.clone(), B.clone()])
		.await
		.expect("index batch");

	assert_eq!(Batch.Kind, Job_Kind::Batch);

	assert_eq!(Batch.Files_Indexed, 2);

	assert!(Context.file_index.read().await.Body.files.contains_key(&B));

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Submitted, 2);

	assert_eq!(View.Counters.Completed, 2);

	assert_eq!(View.Counters.Files_Indexed, 3);

	assert_eq!(View.In_Flight, 0);

	assert!(View.Ledger.iter().any(|Row| {
		Row.Kind == Record_Kind::Completed
			&& Row.Job == Some(Job_Kind::File)
	}));

	assert!(View.Ledger.iter().any(|Row| {
		Row.Kind == Record_Kind::Completed
			&& Row.Job == Some(Job_Kind::Batch)
	}));
}

use crate::Indexing::Background::ReactorIndexer::{
	Entry::Start::Fn as Start,
	Test::Support::{
		Context::Fn as Test_Context,
		Options::Fn as Test_Options,
	},
	View::Index_Settings::Struct as Index_Settings,
	Vocabulary::{
		Job_Kind::Enum as Job_Kind,
		Record_Kind::Enum as Record_Kind,
	},
};
