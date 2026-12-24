impl Struct {
	/// Return the platform default PID path: `/var/run/Air.pid` on Linux,
	/// `<temp_dir>/Air/Air.pid` on macOS, `C:\ProgramData\Air\Air.pid` on
	/// Windows and `./Air.pid` otherwise.
	pub fn DefaultPIDFilePath() -> PathBuf {
		match Self::DetectPlatform() {
			Platform::Linux => PathBuf::from("/var/run/Air.pid"),

			// Dedicated subdir of the per-user temp dir so AcquireLock's
			// `chmod 0o700` on the parent succeeds; chmodding a shared
			// directory such as /tmp fails with EPERM.
			Platform::MacOS => std::env::temp_dir().join("Air").join("Air.pid"),

			Platform::Windows => PathBuf::from("C:\\ProgramData\\Air\\Air.pid"),

			Platform::Unknown => PathBuf::from("./Air.pid"),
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
use crate::AirError;
use crate::Daemon::DaemonStatus::Struct as DaemonStatus;
use crate::Daemon::Platform::Enum as Platform;
use crate::Daemon::PlatformInfo::Struct as PlatformInfo;
use crate::Result;
use crate::dev_log;
use crate::Daemon::DaemonManager::Struct;
