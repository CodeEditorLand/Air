//! # LibraryAir::Indexing::Background::Background::WatcherStatus: snapshot of the watcher's running, pending and corruption state

/// Snapshot of the watcher's running, pending and corruption state.
#[derive(Debug, Clone)]
pub struct BackgroundWatcherStatus {
	/// Whether a watcher is stored on the context.
	pub is_running: bool,

	/// Number of debounced changes waiting to be processed.
	pub pending_count: usize,

	/// Value of the corruption flag.
	pub is_corrupted: bool,
}

/// Validates one watcher status row body.
fn Validate_WatcherStatus(
	_Body: &BackgroundWatcherStatus,
) -> Result<(), String> {
	Ok(())
}

// Kind subject for one watcher status row.
Common::Define_Notice_Kind!(
	WatcherStatusKind,
	"AirIndexingWatcherStatus",
	BackgroundWatcherStatus,
	Columns = ["is_running", "pending_count", "is_corrupted"],
	Validate = Validate_WatcherStatus
);

/// Canonical Container row for one watcher status snapshot.
pub type WatcherStatusRow = Common::Notice::Container<WatcherStatusKind>;

impl BackgroundWatcherStatus {
	/// Stable NoticeID for one watcher status row.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingWatcherStatus:Watcher")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> WatcherStatusRow {
		WatcherStatusRow::From_Body(self.Notice_ID(), self)
	}
}

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use tokio::{
	sync::{Mutex, RwLock, Semaphore},
	task::JoinHandle,
};

use crate::{
	AirError,
	ApplicationState::ApplicationState::ApplicationStateApplicationState,
	Indexing::{
		Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch,
	},
	dev_log,
};
