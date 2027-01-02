//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::ReconfigureUpdatesSettingsWithoutAdvancingGeneration: Reconfigure swaps settings and watcher activity without advancing the generation

/// `Reconfigure` swaps settings and watcher/periodic activity without
/// advancing the generation.
#[tokio::test]
async fn Fn() {
	let Dir = tempfile::tempdir().expect("create temp dir");

	let Context = Test_Context(Dir.path(), false).await;

	let Handle = Start(Test_Options(), Context.clone(), |_| {});

	let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

	assert_eq!(Handle.Start(Settings.clone()).await.expect("start"), 1);

	assert!(!Handle.Snapshot().Watcher_Running);

	let Enabled_Settings = Index_Settings::From_Context(
		&Context,
		vec![Dir.path().to_path_buf()],
	)
	.await;

	assert!(
		Handle
			.Reconfigure(Enabled_Settings.clone())
			.await
			.expect("reconfigure on")
			.Enabled
	);

	Wait_Until(|| Handle.Snapshot().Watcher_Running).await;

	let View = Handle.Snapshot();

	assert_eq!(View.Generation, 1);

	assert!(View.Enabled);

	assert_eq!(View.Settings.Watch_Paths, Enabled_Settings.Watch_Paths);

	assert!(
		!Handle
			.Reconfigure(Settings.clone())
			.await
			.expect("reconfigure off")
			.Enabled
	);

	Wait_Until(|| !Handle.Snapshot().Watcher_Running).await;

	let View = Handle.Snapshot();

	assert_eq!(View.Generation, 1);

	assert!(!View.Enabled);

	assert!(!View.Watcher_Running);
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
