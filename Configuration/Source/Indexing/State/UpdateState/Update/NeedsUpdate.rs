/// Return whether the absolute age of `last_updated` is at least
/// `max_age_minutes`.
pub fn Fn(index:&FileIndex, max_age_minutes:u64) -> bool {
	((chrono::Utc::now() - index.last_updated).num_minutes().abs() as u64)
		>= max_age_minutes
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
