use std::path::PathBuf;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolLocation::Struct as SymbolLocation;
use crate::Result;

/// Set `last_updated` to now, regenerate `index_version` and recompute
/// `index_checksum`.
///
/// # Errors
///
/// Propagates `CalculateIndexChecksum`, which never fails.
pub fn Fn(index:&mut FileIndex) -> Result<()> {
	use crate::Indexing::State::CreateState::Build::CalculateIndexChecksum::Fn as CalculateIndexChecksum;
use crate::Indexing::State::CreateState::Build::GenerateIndexVersion::Fn as GenerateIndexVersion;

	index.last_updated = chrono::Utc::now();

	index.index_version = GenerateIndexVersion();

	index.index_checksum = CalculateIndexChecksum(index)?;

	Ok(())
}
