impl Struct {

	/// Build a launchd plist labelled with `ServiceName`, running the current
	/// executable with `--daemon --mode=launchd` as `RunAsUser` (or `root`).
	pub fn GenerateLaunchdService(&self) -> Result<String> {
		let user = self.PlatformInfo.RunAsUser.as_deref().unwrap_or("root");

		Ok(format!(
			include_str!("../../Launchd.plist"),

			&self.PlatformInfo.ServiceName,

			std::env::current_exe()
				.map(|p| p.display().to_string())
				.unwrap_or_else(|_| "/usr/local/bin/Air".to_string()),

			user
		))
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
