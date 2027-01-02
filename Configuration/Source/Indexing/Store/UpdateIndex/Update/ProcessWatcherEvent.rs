//! # LibraryAir::Indexing::Store::UpdateIndex::Update::ProcessWatcherEvent: apply one watcher event's paths: create and modify events call `UpdateSingleFile`, remove-file events call `RemoveFileFromIndex`, and other kinds are ignored

/// Apply one watcher event's paths: create and modify events call
/// `UpdateSingleFile`, remove-file events call `RemoveFileFromIndex`, and
/// other kinds are ignored.
///
/// # Errors
///
/// Propagates `UpdateIndexMetadata`, which never fails; per-path update
/// errors are ignored.
pub async fn Fn(
	index: &mut FileIndex,

	event: notify::Event,

	config: &IndexingConfig,
) -> Result<WatcherEventResult> {
	let mut updated = 0u32;

	let mut removed = 0u32;

	for file_path in event.paths {
		match event.kind {
			notify::EventKind::Create(notify::event::CreateKind::File) => {
				dev_log!(
					"indexing",
					"[UpdateIndex] File created: {}",
					file_path.display()
				);

				if UpdateSingleFile(index, &file_path, config).await.is_ok() {
					updated += 1;
				}
			},

			notify::EventKind::Modify(notify::event::ModifyKind::Data(_))
			| notify::EventKind::Modify(notify::event::ModifyKind::Name(
				notify::event::RenameMode::Both,
			)) => {
				dev_log!(
					"indexing",
					"[UpdateIndex] File modified: {}",
					file_path.display()
				);

				if UpdateSingleFile(index, &file_path, config).await.is_ok() {
					updated += 1;
				}
			},

			notify::EventKind::Remove(notify::event::RemoveKind::File) => {
				dev_log!(
					"indexing",
					"[UpdateIndex] File removed: {}",
					file_path.display()
				);

				if crate::Indexing::State::UpdateState::Add::RemoveFileFromIndex::Fn(
					index, &file_path,
				)
				.is_ok()

				{
					removed += 1;
				}
			},

			_ => {},
		}
	}

	// Update index metadata
	crate::Indexing::State::UpdateState::Add::UpdateIndexMetadata::Fn(index)?;

	Ok(WatcherEventResultBody { removed, updated }.Into_Row())
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::{
			FileIndex::{
				ContractFileIndex as FileIndexBody,
				FileIndexRow as FileIndex,
			},
			FileMetadata::{
				ContractFileMetadata as FileMetadataBody,
				FileMetadataRow as FileMetadata,
			},
		},
		Store::UpdateIndex::{
			Update::UpdateSingleFile::Fn as UpdateSingleFile,
			Watcher::WatcherEventResult::{
				WatcherEventResultRow as WatcherEventResult,
				WatcherWatcherEventResult as WatcherEventResultBody,
			},
		},
	},
	Result,
	dev_log,
};
