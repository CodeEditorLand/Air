//! # LibraryAir::Logging::LogManager::Rotate::CleanupOldLogs: keep the `MaxFiles` newest `.log` files in `LogDirectory` whose names start with `LogFilePrefix` and remove the rest, counting `.gz` rotated logs

impl LoggingLogManager {
	/// Keep the `MaxFiles` newest `.log` files in `LogDirectory` whose names
	/// start with `LogFilePrefix` and remove the rest; `.gz` files produced by
	/// compression count as rotated logs too. Returns `Ok(())` when the
	/// directory does not exist.
	///
	/// # Errors
	///
	/// Returns the filesystem error when `LogDirectory` cannot be read.
	pub fn CleanupOldLogs(&self) -> Result<()> {
		let log_dir = Path::new(&self.Config.LogDirectory);

		if !log_dir.exists() {
			return Ok(());
		}

		let mut log_files: Vec<_> = std::fs::read_dir(log_dir)?
			.filter_map(|e| e.ok())
			.filter(|e| {
				let Name = e
					.path()
					.file_name()
					.and_then(|Name| Name.to_str())
					.unwrap_or("")
					.to_string();

				(self.Config.LogFilePrefix.is_empty()
					|| Name.starts_with(self.Config.LogFilePrefix.as_str()))
					&& e.path()
						.extension()
						.and_then(|s| s.to_str())
						.map(|ext| ext == "log" || ext == "gz")
						.unwrap_or(false)
			})
			.collect();

		// Sort by modification time (newest first)
		log_files.sort_by(|a, b| {
			let a_time =
				a.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);

			let b_time =
				b.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);

			b_time.cmp(&a_time)
		});

		// Keep only max_files
		for file in log_files.into_iter().skip(self.Config.MaxFiles) {
			let _ = std::fs::remove_file(file.path());
		}

		Ok(())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use crate::{
	AirError,
	Logging::{
		LogManager::LoggingLogManager,
		LogRotationConfig::LogRotationConfig::LogRotationConfiguration as LogRotationConfig,
	},
	Result,
	dev_log,
};
