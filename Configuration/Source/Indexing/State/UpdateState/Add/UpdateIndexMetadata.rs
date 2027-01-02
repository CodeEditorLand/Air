//! # LibraryAir::Indexing::State::UpdateState::Add::UpdateIndexMetadata: set `last_updated` to now, regenerate `index_version` and recompute `index_checksum`

/// Set `last_updated` to now, regenerate `index_version` and recompute
/// `index_checksum`.
///
/// # Errors
///
/// Propagates `CalculateIndexChecksum`, which never fails.
pub fn Fn(index: &mut FileIndex) -> Result<()> {
	index.Body.last_updated = chrono::Utc::now();

	index.Body.index_version = GenerateIndexVersion();

	index.Body.index_checksum = CalculateIndexChecksum(index)?;

	use crate::Indexing::State::CreateState::Build::{
		CalculateIndexChecksum::Fn as CalculateIndexChecksum,
		GenerateIndexVersion::Fn as GenerateIndexVersion,
	};

	Ok(())
}

use std::path::PathBuf;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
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
	Result,
};
