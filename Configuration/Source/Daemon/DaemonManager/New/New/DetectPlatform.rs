impl Struct {
	/// Map `cfg!(target_os)` onto the `Platform` variants.
	pub fn DetectPlatform() -> Platform {
		match Hosted::Platform::Os::Const {
			"linux" => Platform::Linux,

			"macos" => Platform::MacOS,

			"windows" => Platform::Windows,

			_ => Platform::Unknown,
		}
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
