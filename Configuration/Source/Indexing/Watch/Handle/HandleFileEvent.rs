//! # LibraryAir::Indexing::Watch::Handle::HandleFileEvent: apply one filesystem event to the index: index created or modified files, remove deleted files, remove indexed paths under a removed folder, and log folder creation and other kinds

/// Apply one filesystem event to the index: index created or modified
/// files, remove deleted files, remove indexed paths under a removed
/// folder, and log folder creation and other kinds.
///
/// # Errors
///
/// Never returns `Err`; per-path failures are logged and skipped.
pub async fn Fn(
	event: notify::Event,

	index_arc: &RwLock<FileIndex>,

	config: &IndexingConfig,
) -> Result<()> {
	match event.kind {
		notify::EventKind::Create(notify::event::CreateKind::File) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] File created: {}",
					path.display()
				);

				let mut index = index_arc.write().await;

				match crate::Indexing::Store::UpdateIndex::Update::UpdateSingleFile::Fn(
					&mut index, &path, config,
				)
				.await
				{
					Err(e) => {
						dev_log!(
							"indexing",

							"warn: [WatchFile] Failed to index new file {}: {}",

							path.display(),

							e
						);
					},

					Ok(_) => {},
				}
			}
		},

		notify::EventKind::Modify(notify::event::ModifyKind::Data(_))
		| notify::EventKind::Modify(notify::event::ModifyKind::Name(
			notify::event::RenameMode::Both,
		)) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] File modified: {}",
					path.display()
				);

				let mut index = index_arc.write().await;

				match crate::Indexing::Store::UpdateIndex::Update::UpdateSingleFile::Fn(
					&mut index, &path, config,
				)
				.await
				{
					Err(e) => {
						dev_log!(
							"indexing",

							"warn: [WatchFile] Failed to re-index modified \
							 file {}: {}",
							path.display(),

							e
						);
					},

					Ok(_) => {},
				}
			}
		},

		notify::EventKind::Remove(notify::event::RemoveKind::File) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] File removed: {}",
					path.display()
				);

				let mut index = index_arc.write().await;

				match crate::Indexing::State::UpdateState::Add::RemoveFileFromIndex::Fn(
					&mut index, &path,
				) {
					Err(e) => {
						dev_log!(
							"indexing",

							"warn: [WatchFile] Failed to remove file from \
							 index {}: {}",
							path.display(),

							e
						);
					},

					Ok(_) => {},
				}
			}
		},

		notify::EventKind::Create(notify::event::CreateKind::Folder) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] Directory created: {}",
					path.display()
				); // Directories themselves don't need indexing, just their

				// contents
			}
		},

		notify::EventKind::Remove(notify::event::RemoveKind::Folder) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] Directory removed: {}",
					path.display()
				); // Remove all files from this directory

				let mut index = index_arc.write().await;

				let mut paths_to_remove = Vec::new();

				for indexed_path in index.Body.files.keys() {
					if indexed_path.starts_with(&path) {
						paths_to_remove.push(indexed_path.clone());
					}
				}

				for indexed_path in paths_to_remove {
					match crate::Indexing::State::UpdateState::Add::RemoveFileFromIndex::Fn(
						&mut index,

						&indexed_path,
					) {
						Err(e) => {
							dev_log!(
								"indexing",

								"warn: [WatchFile] Failed to remove file {}: \
								 {}",
								indexed_path.display(),

								e
							);
						},

						Ok(_) => {},
					}
				}
			}
		},

		_ => {
			// Ignore other event types
			dev_log!("indexing", "ignored event kind: {:?}", event.kind);
		},
	}

	Ok(())
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
