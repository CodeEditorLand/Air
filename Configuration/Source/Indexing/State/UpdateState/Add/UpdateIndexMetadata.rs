/// Set `last_updated` to now, regenerate `index_version` and recompute
/// `index_checksum`.
///
/// # Errors
///
/// Propagates `CalculateIndexChecksum`, which never fails.
pub fn Fn(index:&mut FileIndex) -> Result<()> {
	index.last_updated = chrono::Utc::now();

	index.index_version = GenerateIndexVersion();

	index.index_checksum = CalculateIndexChecksum(index)?;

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
		FileIndex::ContractFileIndex as FileIndex,
		FileMetadata::ContractFileMetadata as FileMetadata,
		SymbolInfo::ContractSymbolInfo as SymbolInfo,
		SymbolLocation::ContractSymbolLocation as SymbolLocation,
	},
	Result,
};
