//! # LibraryAir::Indexing::Background::ReactorIndexer::View::Index_Settings::From_Context: read the live indexing configuration and combine it with Watch_Paths

impl super::Struct {
	/// Read the live indexing configuration and combine it with `Watch_Paths`.
	pub async fn From_Context(
		Context: &BackgroundIndexerContext,

		Watch_Paths: Vec<PathBuf>,
	) -> Self {
		let Config =
			Context.app_state.GetConfiguration().await.Indexing.clone();

		Self::From_Config(&Config, Watch_Paths)
	}
}

use std::path::PathBuf;

use crate::Indexing::Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext;
