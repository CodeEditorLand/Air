//! # LibraryAir::Indexing::Store::StoreEntry::Save::SaveIndex: serialise `index` to `file_index.json` through the shared `Hosted::File::Port::Local::Atomic_Replace` operation (temp file and rename)

/// Serialise `index` to `file_index.json` through the shared
/// `Hosted::File::Port::Local::Atomic_Replace` operation (temp file and
/// rename).
///
/// # Errors
///
/// Returns `AirError::Validation` when `index` fails row validation,
/// `AirError::Serialization` when serialisation fails, or
/// `AirError::FileSystem` when the temp write or rename fails.
pub async fn Fn(index_directory: &Path, index: &FileIndex) -> Result<()> {
	index.Validate().map_err(AirError::Validation)?;

	let index_file = index_directory.join("file_index.json");

	let content = A!(Serialization(
		serde_json::to_string_pretty(&index.Body),
		"Failed to serialize index"
	))?;

	Hosted::File::Port::Async::Adapter::New(
		Hosted::File::Port::Local::PortLocal::New(),
	)
	.Atomic_Replace(&index_file, content.as_bytes())
	.await
	.map_err(|Error| {
		AirError::FileSystem(format!(
			"Failed to save index file '{}': {}",
			index_file.display(),
			Error
		))
	})?;

	dev_log!(
		"indexing",
		"[StoreEntry] Index saved to: {} ({} files, {} symbols)",
		index_file.display(),
		index.Body.files.len(),
		index.Body.symbol_index.len()
	);

	Ok(())
}

use std::path::Path;

use Hosted::File::Port::{Async, Async::PortAsync as _, Local};

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
