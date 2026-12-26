impl Struct {

	/// Record a change for `path`: a new entry starts with suppressed count
	/// 0; an existing entry gets the new time, the maximum change type and an
	/// incremented suppressed count.
	pub async fn AddChange(&self, path:PathBuf, change_type:FileChangeType) {
		let now = std::time::Instant::now();

		let Path = path.clone();

		let Ok(mut Pending) = self.pending_changes.lock() else {
			return;
		};

		if let Some(Info) = Pending.get_mut(&path) {
			Info.last_seen = now;

			Info.change_type = change_type.max(Info.change_type);

			Info.suppressed_count += 1;

			return;
		}

		let _ = Pending.insert(
			path,

			FileChangeInfo {
				change_type,
				last_seen:now,
				path:Path,
				suppressed_count:0,
			},
		);
	}
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::Struct as FileIndex,
		Watch::{
			FileChangeInfo::Struct as FileChangeInfo,
			Handle::{
				DebouncedEventHandler::Struct,
				FileChangeType::Enum as FileChangeType,
			},
		},
	},
	Result,
	dev_log,
};
