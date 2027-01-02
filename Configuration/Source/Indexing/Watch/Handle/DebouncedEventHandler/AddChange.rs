//! # LibraryAir::Indexing::Watch::Handle::DebouncedEventHandler::AddChange: record a change for `path`: a new entry starts with suppressed count 0; an existing entry gets the new time, the maximum change type and an incremented suppressed count

impl HandleDebouncedEventHandler {
	/// Record a change for `path`: a new entry starts with suppressed count
	/// 0; an existing entry gets the new time, the maximum change type and an
	/// incremented suppressed count. The shared coalescer owns the pending
	/// map, sliding deadline and capacity; a `Full` submission is reported and
	/// dropped without evicting existing entries.
	pub fn AddChange(&self, path: PathBuf, change_type: FileChangeType) {
		let Ok(mut Pending) = self.pending_changes.lock() else {
			return;
		};

		let now = Pending.Uptime();

		let Info = match Pending.Get(&path) {
			Some(Existing) => {
				FileChangeInfoBody {
					change_type: change_type.max(Existing.Body.change_type),

					last_seen: now,

					path: path.clone(),

					suppressed_count: Existing
						.Body
						.suppressed_count
						.saturating_add(1),
				}
				.Into_Row()
			},

			None => {
				FileChangeInfoBody {
					change_type,

					last_seen: now,

					path: path.clone(),

					suppressed_count: 0,
				}
				.Into_Row()
			},
		};

		match Pending.Submit(path, Info) {
			Hosted::Debounce::Submit_Outcome::Full => {
				dev_log!(
					"indexing",
					"warn: [WatchFile] pending change limit {} reached; \
					 dropping change",
					super::Max_Pending
				);
			},

			_ => {},
		}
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
			FileChangeInfo::{
				FileChangeInfoRow as FileChangeInfo,
				HandleFileChangeInfo as FileChangeInfoBody,
			},
			Handle::{
				DebouncedEventHandler::HandleDebouncedEventHandler,
				FileChangeType::HandleFileChangeType as FileChangeType,
			},
		},
	},
	Result,
	dev_log,
};
