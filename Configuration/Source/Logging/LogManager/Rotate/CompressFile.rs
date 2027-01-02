//! # LibraryAir::Logging::LogManager::Rotate::CompressFile: gzip the rotated log at `path` to `<path>.gz` and remove the original

impl LoggingLogManager {
	/// Gzip the rotated log at `path` to `<path>.gz` and remove the original.
	pub fn CompressFile(&self, path: &str) -> crate::Result<()> {
		let Source = std::fs::File::open(path).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to open rotated log {}: {}",
				path, e
			))
		})?;

		let TargetPath = format!("{}.gz", path);

		let mut Encoder = flate2::write::GzEncoder::new(
			std::fs::File::create(&TargetPath).map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create compressed log {}: {}",
					TargetPath, e
				))
			})?,
			flate2::Compression::default(),
		);

		std::io::copy(&mut std::io::BufReader::new(Source), &mut Encoder)
			.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to compress rotated log {}: {}",
					path, e
				))
			})?;

		Encoder.finish().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to finish compressed log {}: {}",
				TargetPath, e
			))
		})?;

		std::fs::remove_file(path).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to remove rotated log {}: {}",
				path, e
			))
		})?;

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
