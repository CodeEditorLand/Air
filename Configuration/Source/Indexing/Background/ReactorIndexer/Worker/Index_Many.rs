//! # LibraryAir::Indexing::Background::ReactorIndexer::Worker::Index_Many: apply one batch of paths to the shared file index

/// Apply one batch of paths to the shared file index.
pub(super) async fn Fn(
	Context: &BackgroundIndexerContext,

	Paths: Vec<PathBuf>,

	Generation: u64,
) -> Result<Report, String> {
	if Paths.is_empty() {
		return Ok(Report::Empty(Job_Kind::Batch, Generation));
	}

	let Config = Context.app_state.GetConfiguration().await.Indexing.clone();

	let mut Index = Context.file_index.write().await;

	match crate::Indexing::Store::UpdateIndex::Update::UpdateFilesBatch::Fn(
		&mut Index, Paths, &Config,
	)
	.await
	{
		Ok(Result) => {
			let mut Report = Report::Empty(Job_Kind::Batch, Generation);

			Report.Files_Indexed = Result.Body.updated_count as usize;

			Report.Files_Removed = Result.Body.removed_count as usize;

			Report.Failures = Result.Body.error_count as usize;

			Ok(Report)
		},

		Err(Error) => Err(format!("failed to update index batch: {Error}")),
	}
}

use std::path::PathBuf;

use crate::Indexing::Background::{
	Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
	ReactorIndexer::{
		Outcome::Report::Struct as Report,
		Vocabulary::Job_Kind::Enum as Job_Kind,
	},
};
