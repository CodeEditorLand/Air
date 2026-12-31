/// Call `RemoveFileFromIndex` for each path in order.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(index:&mut FileIndex, file_paths:&[PathBuf]) -> Result<()> {
	for file_path in file_paths {
		RemoveFileFromIndex(index, file_path)?;
	}

	Ok(())
}

use std::path::PathBuf;

use crate::{
	AirError,
	Indexing::State::{
		CreateState::Contract::{
			FileIndex::ContractFileIndex as FileIndex,
			FileMetadata::ContractFileMetadata as FileMetadata,
			SymbolInfo::ContractSymbolInfo as SymbolInfo,
			SymbolLocation::ContractSymbolLocation as SymbolLocation,
		},
		UpdateState::Add::RemoveFileFromIndex::Fn as RemoveFileFromIndex,
	},
	Result,
};
