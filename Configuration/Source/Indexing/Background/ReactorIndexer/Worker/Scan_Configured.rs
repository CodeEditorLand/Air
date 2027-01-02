//! # LibraryAir::Indexing::Background::ReactorIndexer::Worker::Scan_Configured: run the existing full directory indexer against the configured index directory

/// Run the existing full directory indexer against the configured index
/// directory and persist the index.
pub(super) async fn Fn(
	Context: &BackgroundIndexerContext,

	Generation: u64,
) -> Result<Report, String> {
	let Config = Context.app_state.GetConfiguration().await.Indexing.clone();

	let Directory = Config.IndexDirectory.clone();

	let Index_Directory =
		crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
			&Directory,
		)
		.map_err(|Error| {
			format!("failed to expand index directory `{Directory}`: {Error}")
		})?;

	crate::Indexing::Store::StoreEntry::Save::EnsureIndexDirectory::Fn(
		&Index_Directory,
	)
	.await
	.map_err(|Error| {
		format!(
			"failed to prepare index directory {}: {Error}",
			Index_Directory.display()
		)
	})?;

	let Indexer =
		crate::Indexing::FileIndexer::FileIndexer::FileIndexerFileIndexer {
			AppState: Context.app_state.clone(),

			file_index: Context.file_index.clone(),

			index_directory: Index_Directory,

			file_watcher: Context.file_watcher.clone(),

			indexing_semaphore: Context.indexing_semaphore.clone(),

			corruption_detected: Context.corruption_detected.clone(),
		};

	match Indexer.IndexDirectory(Directory, Vec::new(), Vec::new(), 0).await {
		Ok(Result) => {
			let mut Report = Report::Empty(Job_Kind::Scan, Generation);

			Report.Files_Indexed = Result.Body.files_indexed as usize;

			Report.Failures = Result.Body.files_with_errors as usize;

			Ok(Report)
		},

		Err(Error) => Err(format!("background index scan failed: {Error}")),
	}
}

use crate::Indexing::Background::{
	Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
	ReactorIndexer::{
		Outcome::Report::Struct as Report,
		Vocabulary::Job_Kind::Enum as Job_Kind,
	},
};
