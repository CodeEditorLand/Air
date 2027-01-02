//! # LibraryAir::Indexing::State::UpdateState::Add::RemoveFilesFromIndex: call `RemoveFileFromIndex` for each path in order

/// Call `RemoveFileFromIndex` for each path in order.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(index: &mut FileIndex, file_paths: &[PathBuf]) -> Result<()> {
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
			FileIndex::{
				ContractFileIndex as FileIndexBody,
				FileIndexRow as FileIndex,
			},
			FileMetadata::{
				ContractFileMetadata as FileMetadataBody,
				FileMetadataRow as FileMetadata,
			},
			SymbolInfo::{
				ContractSymbolInfo as SymbolInfoBody,
				SymbolInfoRow as SymbolInfo,
			},
			SymbolLocation::{
				ContractSymbolLocation as SymbolLocationBody,
				SymbolLocationRow as SymbolLocation,
			},
		},
		UpdateState::Add::RemoveFileFromIndex::Fn as RemoveFileFromIndex,
	},
	Result,
};
