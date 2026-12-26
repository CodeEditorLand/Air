impl Struct {

	/// Read the shutdown-requested flag.
	pub async fn IsShutdownRequested(&self) -> bool {
		self.ShutdownRequested.load(Ordering::Acquire)
	}
}

use std::{
	fs,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use tokio::sync::Mutex;

use sha2::{Digest, Sha256};

use crate::{
	AirError,
	Daemon::{
		DaemonManager::Struct,
		DaemonStatus::Struct as DaemonStatus,
		Platform::Enum as Platform,
		PlatformInfo::Struct as PlatformInfo,
	},
	Result,
	dev_log,
};
