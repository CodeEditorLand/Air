//! # LibraryAir::Indexing::Background::ReactorIndexer::Worker::Index_One: index or remove one file in the shared file index

/// Index (or remove) one file in the shared file index.
pub(super) async fn Fn(
	Context: &BackgroundIndexerContext,

	Path: PathBuf,

	Generation: u64,
) -> Result<Report, String> {
	let Config = Context.app_state.GetConfiguration().await.Indexing.clone();

	let mut Index = Context.file_index.write().await;

	match crate::Indexing::Store::UpdateIndex::Update::UpdateSingleFile::Fn(
		&mut Index, &Path, &Config,
	)
	.await
	{
		Ok(Some(_Metadata)) => {
			let mut Report = Report::Empty(Job_Kind::File, Generation);

			Report.Files_Indexed = 1;

			Ok(Report)
		},

		Ok(None) => {
			let mut Report = Report::Empty(Job_Kind::File, Generation);

			Report.Files_Removed = 1;

			Ok(Report)
		},

		Err(Error) => {
			Err(format!("failed to index {}: {Error}", Path.display()))
		},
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
