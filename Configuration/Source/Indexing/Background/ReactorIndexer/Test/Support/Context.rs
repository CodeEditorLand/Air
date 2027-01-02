//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::Support::Context: build a real BackgroundIndexerContext over an empty in-memory index

/// Build a real `BackgroundIndexerContext` over an empty in-memory index.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Test) async fn Fn(
	Root: &std::path::Path,

	Enabled: bool,
) -> Arc<BackgroundIndexerContext> {
	Arc::new(BackgroundIndexerContext::new(
		Arc::new(
			App_State::New(Arc::new(Test_Configuration(Root, Enabled)))
				.await
				.expect("build application state"),
		),
		Arc::new(tokio::sync::RwLock::new(
			FileIndexBody {
				files: BBTreeMap::new(),

				content_index: BBTreeMap::new(),

				symbol_index: BBTreeMap::new(),

				file_symbols: BBTreeMap::new(),

				last_updated: chrono::Utc::now(),

				index_version: String::from("test"),

				index_checksum: String::new(),
			}
			.Into_Row(),
		)),
	))
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::ApplicationState::ApplicationState::ApplicationStateApplicationState as App_State;
use crate::Indexing::Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext;
use crate::Indexing::Background::ReactorIndexer::Test::Support::Configuration::Fn as Test_Configuration;
use crate::Indexing::State::CreateState::Contract::FileIndex::ContractFileIndex as FileIndexBody;
