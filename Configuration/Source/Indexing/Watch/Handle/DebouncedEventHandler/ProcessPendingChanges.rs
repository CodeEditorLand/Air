//! # LibraryAir::Indexing::Watch::Handle::DebouncedEventHandler::ProcessPendingChanges: tick the shared coalescer and apply every pending change whose sliding deadline passed (500 ms), returning one outcome per change in ascending path order

impl HandleDebouncedEventHandler {
	/// Tick the shared coalescer and apply every pending change whose sliding
	/// deadline has passed (500 ms after its latest change), returning one
	/// outcome per applied change in ascending path order.
	///
	/// # Errors
	///
	/// Never returns `Err`; apply failures become
	/// `ProcessedChangeResult::Failed`.
	pub async fn ProcessPendingChanges(
		&self,

		index_arc: &RwLock<FileIndex>,

		config: &IndexingConfig,
	) -> Result<Vec<ProcessedChange>> {
		let mut processed = Vec::new();

		let expired_paths = {
			let Ok(mut Pending) = self.pending_changes.lock() else {
				return Ok(Vec::new());
			};

			let Generation = Pending.Generation();

			match Pending.Tick(Generation) {
				Hosted::Debounce::Tick_Outcome::Ready { Entries } => Entries,

				_ => Vec::new(),
			}
		};

		for (path, change_info) in expired_paths {
			dev_log!(
				"indexing",
				"[WatchFile] Processing debounced change for {} (suppressed: \
				 {})",
				path.display(),
				change_info.Body.suppressed_count
			);

			let result = match change_info.Body.change_type {
				FileChangeType::Created => {
					let mut index = index_arc.write().await;

					crate::Indexing::Store::UpdateIndex::Update::UpdateSingleFile::Fn(
						&mut index, &path, config,
					)
					.await
					.map(|_| ProcessedChangeResult::Success)
					.unwrap_or(ProcessedChangeResult::Failed)
				},

				FileChangeType::Modified => {
					let mut index = index_arc.write().await;

					crate::Indexing::Store::UpdateIndex::Update::UpdateSingleFile::Fn(
						&mut index, &path, config,
					)
					.await
					.map(|_| ProcessedChangeResult::Success)
					.unwrap_or(ProcessedChangeResult::Failed)
				},

				FileChangeType::Removed => {
					let mut index = index_arc.write().await;

					crate::Indexing::State::UpdateState::Add::RemoveFileFromIndex::Fn(
						&mut index, &path,
					)
					.map(|_| ProcessedChangeResult::Success)
					.unwrap_or(ProcessedChangeResult::Failed)
				},
			};

			processed.push(
				ProcessedChangeBody {
					change_type: change_info.Body.change_type,
					path,
					result,
					suppressed_count: change_info.Body.suppressed_count,
				}
				.Into_Row(),
			);
		}

		Ok(processed)
	}
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch::{
			Handle::{
				DebouncedEventHandler::HandleDebouncedEventHandler,
				FileChangeType::HandleFileChangeType as FileChangeType,
				ProcessedChangeResult::HandleProcessedChangeResult as ProcessedChangeResult,
			},
			Processed::ProcessedChange::{
				ProcessedChangeRow as ProcessedChange,
				ProcessedProcessedChange as ProcessedChangeBody,
			},
		},
	},
	Result,
	dev_log,
};
