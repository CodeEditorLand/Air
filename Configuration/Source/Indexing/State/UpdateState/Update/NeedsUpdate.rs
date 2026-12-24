use std::path::PathBuf;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolLocation::Struct as SymbolLocation;
use crate::Result;

/// Return whether the absolute age of `last_updated` is at least
/// `max_age_minutes`.
pub fn Fn(index:&FileIndex, max_age_minutes:u64) -> bool {
	((chrono::Utc::now() - index.last_updated).num_minutes().abs() as u64)
		>= max_age_minutes
}
