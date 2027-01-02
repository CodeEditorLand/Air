//! # LibraryAir::Indexing::Watch::Processed::ValidateWatchPath: verify the path exists, is a directory and can be opened for reading

/// Verify the path exists, is a directory and can be opened for reading.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the path does not exist, is not a
/// directory, or `read_dir` fails.
pub fn Fn(path: &PathBuf) -> Result<()> {
	A!(Guard(
		path.exists(),
		AirError::FileSystem(format!(
			"Watch path does not exist: {}",
			path.display()
		))
	));

	A!(Guard(
		path.is_dir(),
		AirError::FileSystem(format!(
			"Watch path is not a directory: {}",
			path.display()
		))
	));

	// Check read access
	std::fs::read_dir(path).map_err(|e| {
		AirError::FileSystem(format!(
			"Cannot access watch path {}: {}",
			path.display(),
			e
		))
	})?;

	Ok(())
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
