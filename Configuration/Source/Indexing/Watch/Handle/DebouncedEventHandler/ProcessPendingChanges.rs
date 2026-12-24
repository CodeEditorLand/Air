impl Struct {
	/// Remove and apply pending changes at least `age_cutoff` old, returning
	/// one outcome per applied change.
	///
	/// # Errors
	///
	/// Never returns `Err`; apply failures become
	/// `ProcessedChangeResult::Failed`.
	pub async fn ProcessPendingChanges(
		&self,

		age_cutoff:std::time::Duration,

		index_arc:&RwLock<FileIndex>,

		config:&IndexingConfig,
	) -> Result<Vec<ProcessedChange>> {
		let mut processed = Vec::new();

		let expired_paths = {
			let mut expired = Vec::new();

			if let Ok(mut Pending) = self.pending_changes.lock() {
				for (path, change_info) in Pending.iter() {
					if change_info.last_seen.elapsed() >= age_cutoff {
						expired.push((path.clone(), change_info.clone()));
					}
				}

				// Remove expired entries
				for (path, _) in &expired {
					let _ = Pending.remove(path);
				}
			}

			expired
		};

		for (path, change_info) in expired_paths {
			dev_log!(
				"indexing",
				"[WatchFile] Processing debounced change for {} (suppressed: \
				 {})",
				path.display(),
				change_info.suppressed_count
			);

			let result = match change_info.change_type {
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

			processed.push(ProcessedChange {
				change_type:change_info.change_type,
				path,
				result,
				suppressed_count:change_info.suppressed_count,
			});
		}

		Ok(processed)
	}
}

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Watch::Handle::FileChangeType::Enum as FileChangeType;
use crate::Indexing::Watch::Processed::ProcessedChange::Struct as ProcessedChange;
use crate::Indexing::Watch::Handle::ProcessedChangeResult::Enum as ProcessedChangeResult;
use crate::Indexing::Watch::Handle::DebouncedEventHandler::Struct;
